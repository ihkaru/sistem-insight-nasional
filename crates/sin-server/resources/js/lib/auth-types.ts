export interface AuthUserPublic {
  user_id: string;
  email: string;
  full_name: string;
  organization: string;
  role: "developer" | "operator" | "super_admin" | string;
  status: "active" | "pending_approval" | "suspended" | "deactivated" | string;
  email_verified: boolean;
  max_api_keys: number;
  failed_login_attempts: number;
  locked_until: string | null;
  last_login_at: string | null;
  password_changed_at: string;
  suspend_reason: string | null;
  created_at: string;
  updated_at: string;
}

export interface AuthSessionInfo {
  session_id: string;
  user_id: string;
  user_agent: string | null;
  ip_masked: string | null;
  created_at: string;
  last_seen_at: string;
  expires_at: string;
  is_current: boolean;
}

export interface ApiKeyMetadata {
  key_id: string;
  key_prefix: string;
  user_id: string | null;
  owner_email: string | null;
  owner_name: string | null;
  app_name: string;
  organization: string;
  purpose: string;
  scopes: string[];
  allowed_ips: string[];
  rate_limit_per_min: number;
  status: string;
  request_count: number;
  error_count: number;
  rate_limit_hits: number;
  last_used_at: string | null;
  last_used_ip: string | null;
  last_error_code: string | null;
  grace_until: string | null;
  rotated_from_key_id: string | null;
  expires_at: string | null;
  revoked_at: string | null;
  revoke_reason: string | null;
  created_at: string;
}

export interface ApiKeyIssuedResponse {
  api_key: string;
  warning: string;
  metadata: ApiKeyMetadata;
  previous_key?: ApiKeyMetadata | null;
}

export interface KeyDiagnosisReport {
  format_valid: boolean;
  format_version: string;
  checksum_ok: boolean;
  lookup_prefix: string | null;
  status: string;
  hints: string[];
  metadata: ApiKeyMetadata | null;
}

export interface IncidentRecord {
  incident_id: string;
  user_id: string | null;
  reporter_email: string | null;
  key_id: string | null;
  category: string;
  severity: string;
  title: string;
  description: string;
  status: string;
  resolution_note: string | null;
  resolved_by: string | null;
  resolved_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AuditLogEntry {
  audit_id: string;
  actor_user_id: string | null;
  actor_role: string;
  action: string;
  target_type: string;
  target_id: string | null;
  outcome: string;
  ip_masked: string | null;
  detail: Record<string, unknown>;
  created_at: string;
}

export interface AdminAuthOverview {
  total_users: number;
  active_users: number;
  pending_users: number;
  suspended_users: number;
  locked_users: number;
  active_sessions: number;
  total_keys: number;
  active_keys: number;
  rotating_keys: number;
  revoked_keys: number;
  open_incidents: number;
  audit_events_24h: number;
}
