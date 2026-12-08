use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    format!("{:x}", h.finalize())
}

/// Constant-time byte comparison to prevent timing side-channel leaks on API keys.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitDecision {
    pub allowed: bool,
    pub limit: u32,
    pub remaining: u32,
    pub reset_epoch_secs: u64,
    pub retry_after_secs: u64,
}

#[derive(Debug, Clone, Copy)]
struct WindowBucket {
    window_start: Instant,
    reset_epoch_secs: u64,
    count: u32,
}

/// Lightweight, thread-safe, bounded-memory per-caller tiered rate limiter (`old-coder-api` Gate 6).
pub struct TieredRateLimiter {
    window: Duration,
    buckets: Mutex<HashMap<String, WindowBucket>>,
}

impl TieredRateLimiter {
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<TieredRateLimiter> = OnceLock::new();
        INSTANCE.get_or_init(|| TieredRateLimiter::new(Duration::from_secs(60)))
    }

    pub fn check(&self, key: &str, limit: u32) -> RateLimitDecision {
        let eff_limit = limit.max(1);
        let now = Instant::now();
        let now_epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let Ok(mut map) = self.buckets.lock() else {
            return RateLimitDecision {
                allowed: true,
                limit: eff_limit,
                remaining: eff_limit.saturating_sub(1),
                reset_epoch_secs: now_epoch + self.window.as_secs(),
                retry_after_secs: 0,
            };
        };

        // Bounded memory GC when caller cardinality grows.
        if map.len() > 4096 {
            map.retain(|_, b| now.duration_since(b.window_start) < self.window);
        }

        let entry = map.entry(key.to_string()).or_insert_with(|| WindowBucket {
            window_start: now,
            reset_epoch_secs: now_epoch + self.window.as_secs(),
            count: 0,
        });

        let elapsed = now.duration_since(entry.window_start);
        if elapsed >= self.window {
            entry.window_start = now;
            entry.reset_epoch_secs = now_epoch + self.window.as_secs();
            entry.count = 0;
        }

        if entry.count >= eff_limit {
            let retry = self
                .window
                .saturating_sub(now.duration_since(entry.window_start))
                .as_secs()
                .max(1);
            return RateLimitDecision {
                allowed: false,
                limit: eff_limit,
                remaining: 0,
                reset_epoch_secs: entry.reset_epoch_secs,
                retry_after_secs: retry,
            };
        }

        entry.count += 1;
        RateLimitDecision {
            allowed: true,
            limit: eff_limit,
            remaining: eff_limit.saturating_sub(entry.count),
            reset_epoch_secs: entry.reset_epoch_secs,
            retry_after_secs: 0,
        }
    }
}

#[derive(Debug, Clone)]
enum IdempotencyEntry {
    InFlight {
        body_hash: String,
        created_at: Instant,
    },
    Completed {
        body_hash: String,
        status_code: u16,
        body: Value,
        created_at: Instant,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum IdempotencyBegin {
    Proceed,
    Replay { status_code: u16, body: Value },
    ConflictBodyMismatch,
    ConflictInFlight,
}

/// Optional `Idempotency-Key` store for mutating POST endpoints (`old-coder-api` Gate 5).
pub struct IdempotencyStore {
    ttl: Duration,
    entries: Mutex<HashMap<String, IdempotencyEntry>>,
}

impl IdempotencyStore {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: Mutex::new(HashMap::new()),
        }
    }

    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<IdempotencyStore> = OnceLock::new();
        INSTANCE.get_or_init(|| IdempotencyStore::new(Duration::from_secs(6 * 3600)))
    }

    pub fn begin(&self, scoped_key: &str, body_hash: &str) -> IdempotencyBegin {
        let now = Instant::now();
        let Ok(mut map) = self.entries.lock() else {
            return IdempotencyBegin::Proceed;
        };
        if map.len() > 2048 {
            map.retain(|_, v| {
                let ts = match v {
                    IdempotencyEntry::InFlight { created_at, .. } => *created_at,
                    IdempotencyEntry::Completed { created_at, .. } => *created_at,
                };
                now.duration_since(ts) < self.ttl
            });
        }

        if let Some(existing) = map.get(scoped_key) {
            let expired = match existing {
                IdempotencyEntry::InFlight { created_at, .. } => {
                    now.duration_since(*created_at) >= self.ttl
                }
                IdempotencyEntry::Completed { created_at, .. } => {
                    now.duration_since(*created_at) >= self.ttl
                }
            };
            if !expired {
                return match existing {
                    IdempotencyEntry::InFlight { body_hash: bh, .. } => {
                        if bh != body_hash {
                            IdempotencyBegin::ConflictBodyMismatch
                        } else {
                            IdempotencyBegin::ConflictInFlight
                        }
                    }
                    IdempotencyEntry::Completed {
                        body_hash: bh,
                        status_code,
                        body,
                        ..
                    } => {
                        if bh != body_hash {
                            IdempotencyBegin::ConflictBodyMismatch
                        } else {
                            IdempotencyBegin::Replay {
                                status_code: *status_code,
                                body: body.clone(),
                            }
                        }
                    }
                };
            }
        }

        map.insert(
            scoped_key.to_string(),
            IdempotencyEntry::InFlight {
                body_hash: body_hash.to_string(),
                created_at: now,
            },
        );
        IdempotencyBegin::Proceed
    }

    pub fn complete(&self, scoped_key: &str, body_hash: &str, status_code: u16, body: Value) {
        let Ok(mut map) = self.entries.lock() else {
            return;
        };
        map.insert(
            scoped_key.to_string(),
            IdempotencyEntry::Completed {
                body_hash: body_hash.to_string(),
                status_code,
                body,
                created_at: Instant::now(),
            },
        );
    }

    pub fn abort(&self, scoped_key: &str) {
        if let Ok(mut map) = self.entries.lock() {
            map.remove(scoped_key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rate_limiter_enforces_limit_and_reports_remaining_and_retry_after() {
        let rl = TieredRateLimiter::new(Duration::from_secs(60));
        let d1 = rl.check("caller-a:read", 2);
        assert!(d1.allowed);
        assert_eq!(d1.remaining, 1);

        let d2 = rl.check("caller-a:read", 2);
        assert!(d2.allowed);
        assert_eq!(d2.remaining, 0);

        let d3 = rl.check("caller-a:read", 2);
        assert!(!d3.allowed);
        assert_eq!(d3.remaining, 0);
        assert!(d3.retry_after_secs >= 1);

        // Separate caller bucket unaffected
        let other = rl.check("caller-b:read", 2);
        assert!(other.allowed);
    }

    #[test]
    fn idempotency_store_handles_inflight_replay_and_body_mismatch() {
        let store = IdempotencyStore::new(Duration::from_secs(300));
        let h1 = sha256_hex(b"{\"kind\":\"snapshot\"}");
        let h2 = sha256_hex(b"{\"kind\":\"docs\"}");

        assert_eq!(store.begin("k1", &h1), IdempotencyBegin::Proceed);
        assert_eq!(store.begin("k1", &h1), IdempotencyBegin::ConflictInFlight);
        assert_eq!(
            store.begin("k1", &h2),
            IdempotencyBegin::ConflictBodyMismatch
        );

        store.complete("k1", &h1, 201, json!({"ok": true}));
        assert_eq!(
            store.begin("k1", &h1),
            IdempotencyBegin::Replay {
                status_code: 201,
                body: json!({"ok": true})
            }
        );
        assert_eq!(
            store.begin("k1", &h2),
            IdempotencyBegin::ConflictBodyMismatch
        );
    }

    #[test]
    fn constant_time_eq_compares_safely() {
        assert!(constant_time_eq(b"secret-key", b"secret-key"));
        assert!(!constant_time_eq(b"secret-key", b"secret-kez"));
        assert!(!constant_time_eq(b"short", b"longer"));
    }
}
