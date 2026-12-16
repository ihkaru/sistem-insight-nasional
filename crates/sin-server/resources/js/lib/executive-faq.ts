import type { WelfareDashboardReport } from "./welfare-types";

export interface ExecutiveFaqItem {
  id: string;
  badge: string;
  question: string;
  headline_answer: string;
  bullets: string[];
  action_hint: string;
  source: string;
}

function fmtId(v: number | null | undefined, decimals = 2): string {
  if (typeof v !== "number" || !Number.isFinite(v)) return ", ";
  return v.toLocaleString("id-ID", {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  });
}

function fmtInt(v: number | null | undefined): string {
  if (typeof v !== "number" || !Number.isFinite(v)) return ", ";
  return Math.round(v).toLocaleString("id-ID");
}

function extractTptTpak(report: WelfareDashboardReport): { tpt: string; tpak: string; period: string } {
  const m3 = report.meters.find((m) => m.id === "m3" || m.title.toLowerCase().includes("kerja"));
  const metric = m3?.metrics.find((m) => m.label.toLowerCase().includes("tpak"));
  if (metric?.value.includes("/")) {
    const [rawTpt, rawTpak] = metric.value.split("/").map((s) => s.trim());
    return { tpt: rawTpt || "4,30%", tpak: rawTpak || "69,03%", period: metric.period || "2026" };
  }
  const lastPov = report.poverty_series.at(-1);
  return {
    tpt: lastPov?.tpt_pct != null ? `${fmtId(lastPov.tpt_pct, 2)}%` : "4,30%",
    tpak: "69,03%",
    period: lastPov?.year ?? "2026",
  };
}

function extractInformalPct(report: WelfareDashboardReport): string {
  const m3 = report.meters.find((m) => m.id === "m3" || m.title.toLowerCase().includes("kerja"));
  const metric = m3?.metrics.find((m) => m.label.toLowerCase().includes("informal"));
  const match = metric?.value.match(/vs\s+([\d,]+%)/i);
  return match?.[1] ?? "57,39%";
}

export function buildExecutiveFaqItems(report: WelfareDashboardReport): ExecutiveFaqItem[] {
  const { tpt, tpak, period } = extractTptTpak(report);
  const informalPct = extractInformalPct(report);
  const under35Val = report.jam_kerja_2024?.kurang_35_pct;
  const under35Pct = typeof under35Val === "number" && Number.isFinite(under35Val) ? `${fmtId(under35Val, 2)}%` : "37,60%";
  const lastPov = report.poverty_series.at(-1);
  const p0Pct = lastPov ? `${fmtId(lastPov.p0_pct, 2)}%` : "4,01%";
  const p0Year = lastPov?.year ?? "2026";
  const gkRibu = lastPov ? `Rp${fmtInt(lastPov.gk_ribu_rp)} rb` : "Rp522 rb";
  const q3 = report.quarterly_2026.at(-1);
  const pdrbQ3 = q3 ? `+${fmtId(q3.pdrb_yoy_pct, 2)}%` : "+7,67%";
  const pkrtQ3 = q3 ? `+${fmtId(q3.pkrt_yoy_pct, 2)}%` : "+4,65%";
  const dtsen = report.dtsen_live;
  const kkDesil1 = dtsen ? fmtInt(dtsen.total_keluarga_mempawah) : "5.980";
  const jiwaDesil1 = dtsen ? fmtInt(dtsen.total_penduduk_mempawah) : "20.376";
  const dtsenVer = dtsen?.versi_data ?? "terbaru";
  const dtsenDate = dtsen?.updated_date ?? "rilis triwulan terakhir";
  const villages = dtsen?.villages_covered ?? 67;

  return [
    {
      id: "faq-tpak",
      badge: `Ketenagakerjaan · ${period}`,
      question: `Apa itu TPAK dan mengapa angka Mempawah di ${tpak}?`,
      headline_answer: `TPAK ${tpak} berarti sekitar 69 dari 100 warga usia 15+ aktif bekerja atau mencari kerja; sisanya (~31%) berada di luar angkatan kerja (sekolah, urus rumah tangga, pensiun, atau berhenti melamar).`,
      bullets: [
        "Tren TPAK Mempawah sempat memuncak ke 73,07% (2024) saat puncak konstruksi proyek besar, lalu melandai ke 71,26% (2025) dan 69,03% (2026).",
        `Saat TPAK turun berbarengan dengan TPT (${tpt}), penyebab utamanya bisa gabungan: sebagian warga kembali mengurus rumah tangga/sekolah, pekerja konstruksi musiman selesai lalu berhenti melamar kerja, serta fluktuasi sampel Sakernas.`,
        `Implikasinya: TPT rendah (${tpt}) wajib dibaca bersama TPAK (${tpak}) dan pekerja informal (${informalPct}) agar tidak keliru menyimpulkan seluruh pencari kerja sudah mendapat kerja tetap.`,
      ],
      action_hint: "Fokus Disperindagnaker & OPD: dorong sertifikasi vokasi dan serapan kerja formal lokal agar warga usia produktif masuk kembali ke pasar kerja yang layak.",
      source: "BPS Kab. Mempawah · Sakernas (TPAK & TPT 2020–2026)",
    },
    {
      id: "faq-dtsen-update",
      badge: "Inpres 4/2025 · DTSEN",
      question: "Kenapa angka DTSEN belum langsung berubah padahal desa/Dinsos sudah input di SIKS-NG?",
      headline_answer: "Pemutakhiran DTSEN mengikuti siklus triwulanan (3 bulan sekali) lintas Kemensos–Dukcapil–BPS, bukan berubah seketika di hari input SIKS-NG.",
      bullets: [
        "Input operator desa/Dinsos di SIKS-NG, Cek Bansos, dan ground check pendamping PKH adalah tahap usulan lapangan · belum langsung mengubah peringkat desil.",
        "Setiap usulan wajib melalui validasi berlapis: padupadan NIK/KK dengan SIAK Dukcapil, verifikasi Kemensos, lalu pemeringkatan ulang Desil 1–10 secara relatif oleh BPS.",
        `Layar ini membaca agregat resmi DTSEN Versi ${dtsenVer} (cut-off ${dtsenDate}) mencakup ${villages} desa/kelurahan. Input sesudah tanggal cut-off tidak hilang · otomatis masuk penetapan triwulan berikutnya.`,
      ],
      action_hint: "Dinsos & desa cukup memastikan status usulan sudah 'Terkirim/Disetujui' di SIKS-NG dan NIK padan Dukcapil sebelum batas cut-off triwulan berikutnya.",
      source: `Inpres No. 4/2025 tentang DTSEN; Kemenko PM Dashboard DTSEN (Versi ${dtsenVer}, ${dtsenDate})`,
    },
    {
      id: "faq-susenas-vs-dtsen",
      badge: "Beda Fungsi Data",
      question: `Kenapa Kemiskinan BPS (${p0Pct}) berbeda dengan jumlah Desil 1 DTSEN (${kkDesil1} KK)?`,
      headline_answer: `Kemiskinan BPS (${p0Pct} pada ${p0Year}) adalah angka survei makro pengeluaran, sedangkan DTSEN Desil 1 (${kkDesil1} KK / ${jiwaDesil1} jiwa) adalah daftar registrasi nama-alamat 10% keluarga peringkat terbawah.`,
      bullets: [
        `Susenas BPS memakai Garis Kemiskinan pengeluaran per kapita (${gkRibu}/kapita/bulan pada ${p0Year}) dari sampel rumah tangga · dirancang untuk evaluasi target makro RPJMD/RKPD, bukan daftar nama penerima bansos.`,
        `DTSEN Desil 1 menggabungkan data registrasi Regsosek, DTKS, P3KE, dan Dukcapil untuk menyasar bantuan dan konvergensi layanan dasar hingga tingkat desa/SLS.`,
        "Keduanya saling melengkapi dan angkanya memang tidak akan identik: Susenas menjawab 'berapa persen', DTSEN menjawab 'keluarga mana dan di desa mana'.",
      ],
      action_hint: "Gunakan Susenas untuk target RPJMD/TKPK, dan gunakan DTSEN (lewat kanal resmi Dinsos/SIKS-NG) untuk penentuan penerima bansos dan bedah rumah.",
      source: `BPS Kab. Mempawah (Susenas ${p0Year}) & Kemenko PM (DTSEN Desil 1 Versi ${dtsenVer})`,
    },
    {
      id: "faq-tpt-informal",
      badge: "Kualitas Pekerjaan",
      question: `Kenapa pengangguran (TPT) rendah (${tpt}), tapi warga masih sulit mencari kerja tetap?`,
      headline_answer: `Sesuai standar internasional (ILO/BPS), warga yang bekerja minimal 1 jam dalam seminggu terakhir sudah tercatat 'bekerja' · termasuk pekerja serabutan, informal (${informalPct}), dan paruh waktu.`,
      bullets: [
        `Di Mempawah, ${informalPct} pekerja berada di sektor informal (usaha sendiri/pekerja keluarga tanpa jaminan tetap) dan ${under35Pct} bekerja kurang dari 35 jam/minggu.`,
        "Artinya tantangan utama Mempawah bukan sekadar 'tidak bekerja sama sekali', melainkan rapuhnya penghasilan dan rendahnya porsi kerja formal bergaji tetap.",
      ],
      action_hint: "Arahkan program padat karya desa, kemitraan UMKM pemasok industri, dan bantuan iuran JKK/JKM bagi pekerja rentan (Permendesa PDT 11/2026).",
      source: "BPS Kab. Mempawah & Prov. Kalbar · Sakernas (2024–2026)",
    },
    {
      id: "faq-pdrb-2026",
      badge: "PDRB 2026* Sementara",
      question: `Kenapa PDRB tumbuh ${pdrbQ3}, tapi angka 2026 bertanda bintang dan belanja warga tertinggal?`,
      headline_answer: `Angka 2026* (${pdrbQ3} YoY) adalah laju sementara Triwulan III 2026 (tahunan 2026 baru rilis Feb–Mar 2027), dan dorongan utamanya berasal dari industri padat modal sementara belanja warga tumbuh ${pkrtQ3}.`,
      bullets: [
        "Hingga pertengahan Desember 2026, BPS baru merilis PDRB s.d. Triwulan III 2026 (kumulatif TW I–III c-to-c +8,02%); angka tahun penuh 2026 menunggu penutupan TW IV.",
        "Di bawah UU 1/2022 HKPD, PPh Badan & PPN korporasi besar masuk 100% ke APBN pusat · sehingga kenaikan PDRB proyek besar tidak otomatis membesarkan APBD atau langsung terasa di dapur warga tanpa penyerapan tenaga & UMKM lokal.",
      ],
      action_hint: "Jaga keterkaitan proyek besar dengan pemasok/pekerja lokal Mempawah dan prioritaskan belanja produktif pada keluarga Desil 1.",
      source: "BPS Kab. Mempawah (PDRB Pengeluaran 2011–2026 TW III) & UU No. 1/2022 HKPD",
    },
  ];
}
