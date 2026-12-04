import type { PriceRow } from "./types";

export const SP2KP_BASE = "https://api-sp2kp.kemendag.go.id";
const PAGE = 500;

type FetchFn = (url: string) => Promise<Response>;

/**
 * Whitelist projection. Only the fields below survive, so staff identity objects the public API
 * returns (creator, created_by_user, verifikasi_*_by_user) can never reach a brief or a log.
 */
export function toPriceRow(raw: any): PriceRow | null {
  const harga = Number.parseFloat(raw?.harga);
  const variantId = Number(raw?.variant_id);
  const tanggal = String(raw?.tanggal ?? "").slice(0, 10);
  const nama = raw?.variant?.nama;
  if (!Number.isFinite(harga) || harga <= 0 || !Number.isFinite(variantId) || !/^\d{4}-\d{2}-\d{2}$/.test(tanggal) || !nama) return null;
  return {
    tanggal,
    variantId,
    variantNama: String(nama),
    harga,
    satuan: String(raw?.satuan?.display ?? ""),
    jumlahPedagang: raw?.jumlah_pedagang == null ? null : Number(raw.jumlah_pedagang),
  };
}

export async function fetchHargaHarian(
  pasarId: number,
  start: string,
  end: string,
  fetchFn: FetchFn = (u) => fetch(u, { signal: AbortSignal.timeout(30_000) }),
): Promise<PriceRow[]> {
  const rows: PriceRow[] = [];
  for (let skip = 0; ; skip += PAGE) {
    const url = `${SP2KP_BASE}/trx/harga-harian?skip=${skip}&take=${PAGE}&tanggal_start=${start}&tanggal_end=${end}&tipe_komoditas_id=1&pasar_id=${pasarId}`;
    const res = await fetchFn(url);
    if (!res.ok) throw new Error(`SP2KP responded ${res.status} for harga-harian`);
    const body = (await res.json()) as { data?: unknown[] };
    const page = Array.isArray(body.data) ? body.data : [];
    for (const raw of page) {
      const row = toPriceRow(raw);
      if (row) rows.push(row);
    }
    if (page.length < PAGE) return rows;
  }
}
