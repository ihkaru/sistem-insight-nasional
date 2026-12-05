import { formatDirection, formatNumber, formatShare, formatCount, monthName } from "./format.ts";
import { buildMilestones } from "./calendar.ts";
import { epssLabel, findIndicator, lastOf, targetYearOf, targetedIndicators } from "./lookup.ts";
import { SLIDES } from "./slides/index.ts";
import type { SlideContext, SpeakerNote } from "./types.ts";

interface NoteSpec {
  title: string;
  section: string;
  minutes: number;
  purpose: string;
  talk: (ctx: SlideContext) => string[];
  transition: string;
}

const NONE = "belum ada data";

function statusCounts(ctx: SlideContext) {
  const items = targetedIndicators(ctx.model);
  return { total: items.length, met: items.filter((i) => i.status === "tercapai").length, missing: items.filter((i) => i.status === "belum-ada-data-tahun-target").length };
}

const NOTES: Record<string, NoteSpec> = {
  cover: {
    title: "Indikator strategis Kabupaten Mempawah", section: "Pembuka", minutes: 0.8,
    purpose: "Menyatakan bahwa ini prototipe uji masukan dan apa yang diminta dari pendengar.",
    talk: (c) => ["Ini prototipe, bukan laporan resmi.", `Semua angka dibangkitkan kode dari satu berkas model, data diambil ${c.model.meta.retrieved}.`, "Di akhir ada tiga pertanyaan singkat yang dijawab lewat kartu reaksi."],
    transition: "Mulai dari hal yang paling mudah diperiksa: status indikator terhadap target.",
  },
  "status-board": {
    title: "Status target RPJMD", section: "Indikator RPJMD", minutes: 1.5,
    purpose: "Memberi gambaran awal indikator mana yang memenuhi target dan mana yang belum bisa dinilai.",
    talk: (c) => { const s = statusCounts(c); return [`${s.met} dari ${s.total} indikator memenuhi target ${targetYearOf(c.model) ?? NONE}.`, `${s.missing} indikator belum bisa dinilai karena angka tahun target belum ada pada tabel BPS.`, "Status ditulis dengan kata dan bentuk, bukan warna saja.", "Belum bisa dinilai berbeda dari belum memenuhi."]; },
    transition: "Status tidak menunjukkan posisi relatif. Berikutnya peringkat di antara kab/kota.",
  },
  ranking: {
    title: "Peringkat di antara kab/kota", section: "Indikator RPJMD", minutes: 1.3,
    purpose: "Menunjukkan kedudukan Mempawah dibanding kab/kota lain, terpisah dari status target.",
    talk: () => ["Peringkat 1 berarti terbaik menurut arah indikator masing-masing.", "Tahun data berbeda antar indikator, jadi baca peringkat per baris.", "Batang beraksen adalah peringkat paling jauh dari yang terbaik, bukan vonis."],
    transition: "Satu indikator berubah paling tajam dan perlu dibaca hati-hati: pengangguran terbuka.",
  },
  "tpt-timeline": {
    title: "TPT dan TPAK", section: "Indikator RPJMD", minutes: 1.5,
    purpose: "Menyajikan perubahan TPT terbaru lengkap dengan tanda hati-hati.",
    talk: (c) => { const t = findIndicator(c.model, "tpt"); const k = findIndicator(c.model, "tpak"); const ch = t?.change; return [ch ? `TPT ${formatDirection(ch.delta, t!.decimals)} pada ${ch.to.year}, terbesar ke-${ch.biggestRank} dari ${ch.of} perubahan.` : `TPT: ${NONE}.`, k?.change ? `TPAK ikut ${formatDirection(k.change.delta, k.decimals)} pada tahun yang sama.` : `TPAK: ${NONE}.`, "Urutan perubahan adalah heuristik, bukan uji signifikansi. RSE kabupaten diperiksa dulu.", "Seri punya tahun yang kosong, jadi jendela tidak sepenuhnya rapat."]; },
    transition: "Angka turun belum menjelaskan sebabnya. Ada lebih dari satu bacaan.",
  },
  "tpt-readings": {
    title: "Dua bacaan penurunan TPT", section: "Indikator RPJMD", minutes: 1.5,
    purpose: "Menahan klaim sebab dan menunjukkan bukti yang diperlukan untuk memilih bacaan.",
    talk: () => ["Kedua bacaan berlabel hipotesis. Tidak ada yang diklaim benar.", "Bacaan A butuh angka absolut penduduk bekerja dan penganggur.", "Bacaan B butuh angkatan kerja absolut, RSE, dan catatan metode survei.", "Mintalah pendengar menambah bacaan lain bila ada."],
    transition: "Salah satu usulan arah: memindahkan fokus ke pekerja formal. Apa datanya?",
  },
  "formal-work": {
    title: "Usulan fokus pekerja formal", section: "Indikator RPJMD", minutes: 1.3,
    purpose: "Menunjukkan data pekerja formal yang ada dan yang harus dicari sebelum dijadikan target.",
    talk: (c) => { const w = c.model.workforce; return [w ? `Pekerja formal ${formatCount(w.formal)} dari ${formatCount(w.total)} penduduk bekerja pada ${w.year}, ${formatShare(w.share)}.` : `Pekerja formal: ${NONE}.`, "Definisi pekerja formal di sini adalah penyederhanaan, perlu dicek ke definisi resmi.", "Satu tahun belum cukup untuk menetapkan target. Usulan ini belum diuji."]; },
    transition: "Rangkum tiga pesan dari bagian indikator sebelum pindah ke keuangan.",
  },
  messages: {
    title: "Tiga pesan untuk forum", section: "Indikator RPJMD", minutes: 1.0,
    purpose: "Merangkum bagian indikator menjadi tiga kalimat yang bisa dibawa ke forum.",
    talk: () => ["Pesan satu: sebagian target terpenuhi, sebagian belum bisa dinilai.", "Pesan dua: perubahan TPT belum bisa dikaitkan dengan satu sebab.", "Pesan tiga: pekerja formal perlu seri data lebih panjang."],
    transition: "Bagian berikutnya melihat data sektoral di lokus prioritas: BPKAD lebih dulu.",
  },
  "bpkad-kpi": {
    title: "BPKAD: rasio keuangan", section: "Keuangan daerah", minutes: 1.3,
    purpose: "Menunjukkan empat rasio realisasi dan satu rasio yang menjadi sorotan.",
    talk: (c) => { const l = lastOf(c.model.bpkad.years); return [l?.capexRealisation != null ? `Realisasi belanja modal ${formatShare(l.capexRealisation)} pada ${l.year}.` : `Belanja modal: ${NONE}.`, l?.ownRevenueRealisation != null ? `Realisasi PAD ${formatShare(l.ownRevenueRealisation)}, melampaui anggaran bila di atas 100%.` : `PAD: ${NONE}.`, "Penyebab perubahan realisasi tidak diklaim di deck ini."]; },
    transition: "Sebelum angka ini dipakai, perlu tahu seberapa bisa dipercaya dan seberapa baru datanya.",
  },
  "bpkad-quality": {
    title: "BPKAD: mutu dan kemutakhiran data", section: "Keuangan daerah", minutes: 1.3,
    purpose: "Menjelaskan mutu dan ketertinggalan data BPKAD sebagai bahan bukti dukung.",
    talk: (c) => { const f = c.model.freshness.find((x) => x.organization === "BPKAD"); return [f?.lagYears != null ? `Data terbaru tertinggal ${f.lagYears} tahun dari ${c.model.meta.referenceYear}.` : `Ketertinggalan: ${NONE}.`, "Uji konsistensi surplus hanya bisa dijalankan pada tahun yang berkasnya memuat baris itu.", "Selisih dengan BPS kecil, jadi dua sumber hampir sama.", "Tanggal ubah di portal tampak seragam, bukan penanda data baru."]; },
    transition: "Lokus kedua punya ciri lain: lonjakan jumlah izin dan data investasi yang rawan salah baca.",
  },
  dpmptsp: {
    title: "DPMPTSP-UKM: NIB dan investasi", section: "Perizinan dan investasi", minutes: 1.5,
    purpose: "Menunjukkan pola NIB per tahun dan menandai risiko salah baca pada data investasi.",
    talk: (c) => { const y = lastOf(c.model.dpmptsp.nib); return [y ? `NIB tahun ${y.year} berjumlah ${formatCount(y.total)}, ${formatShare(y.peak.share)} terbit pada ${monthName(y.peak.month)}.` : `NIB: ${NONE}.`, "Sebab lonjakan belum diketahui. Bacaan yang perlu diuji, semuanya hipotesis: pendaftaran massal, perubahan pencatatan, atau koreksi data.", "Data investasi punya notasi dan satuan yang tidak konsisten, jangan dikutip apa adanya.", `Rasio ${formatNumber(c.model.dpmptsp.investment.rows[0]?.recomputedPct ?? 0, 2)}% perlu dicek ke sumber sebelum dipakai.`]; },
    transition: "Sekarang lihat gambaran besarnya: lapis data mana yang ada dan mana yang terkunci.",
  },
  layers: {
    title: "Tiga lapis data", section: "Peta data", minutes: 1.0,
    purpose: "Menyatakan terang-terangan apa yang ada dan apa yang tidak ada di tiap lapis data.",
    talk: () => ["Lapis makro dan sektoral berasal dari data publik yang diambil dan disimpan di repo.", "Setiap lapis menyebut hal yang belum ada, bukan hanya yang ada.", "Lapis mikro terkunci. Deck tidak memuat mikrodata, hanya akan memuat agregat berbatas sel minimum yang disetujui."],
    transition: "Kembali ke tujuan: apa kaitannya dengan penilaian EPSS?",
  },
  epss: {
    title: "EPSS: hasil terbaru dan target", section: "EPSS", minutes: 1.5,
    purpose: "Memisahkan klaim praktisi, skor arsip, dan target dokumen lokal.",
    talk: (c) => { const e = c.model.epss; const a = lastOf([...e.assessments].sort((x, y) => x.cycleYear - y.cycleYear)); return [a ? `Hasil final EPSS ${a.cycleYear} menurut praktisi: IPS ${formatNumber(a.ips, 2)}, peringkat ${a.rankKalbar}. Belum ada dokumen resmi yang diarsipkan.` : `Hasil terbaru: ${NONE}.`, `Skor pleno ${formatNumber(e.archiveStageIps, 3)} berdiri sendiri dan belum direkonsiliasi per indikator.`, "Skor naik dari EPSS 2024 tetapi peringkat turun. Itu perlu skor kab/kota lain untuk dibaca.", `Target IPS ${formatNumber(e.targetIps2028, 2)} dari dokumen lokal, dengan bukti dukung 2026 dan 2027.`]; },
    transition: "Target butuh langkah bertenggat. Berikut tenggat yang sudah terverifikasi.",
  },
  roadmap: {
    title: "Tenggat menuju siklus berikutnya", section: "EPSS", minutes: 1.2,
    purpose: "Menunjukkan tenggat terverifikasi yang bisa dijadikan pegangan kerja.",
    talk: (c) => [`${buildMilestones(c.calendar).length} tenggat dikutip dari kalender, hanya yang berbukti teks diarsipkan atau dokumen lokal.`, "Tenggat berulang dihitung dengan konvensi minggu repo, bukan definisi hukum.", `Tanggal pleno ${epssLabel(c.calendar)} belum diketahui.`],
    transition: "Terakhir, saya minta tanggapan Anda.",
  },
  closing: {
    title: "Tiga pertanyaan uji", section: "Penutup", minutes: 1.0,
    purpose: "Mengumpulkan reaksi atas tiga pertanyaan uji lewat kartu reaksi lokal.",
    talk: () => ["Ajukan tiga pertanyaan dan beri waktu memilih.", "Reaksi tersimpan hanya di peramban ini. Salin log lalu kirim manual bila bersedia.", "Catat bagian yang diminta tambahan."],
    transition: "Tutup dengan ucapan terima kasih dan tindak lanjut sesuai tanggapan.",
  },
};

export function buildSpeakerNotes(base: Omit<SlideContext, "position" | "total">): SpeakerNote[] {
  const total = SLIDES.length;
  return SLIDES.map((slide, index) => {
    const spec = NOTES[slide.id];
    if (!spec) throw new Error(`Catatan penyaji belum ada untuk slide ${slide.id}`);
    const ctx: SlideContext = { ...base, position: index + 1, total };
    return { id: slide.id, title: spec.title, section: spec.section, minutes: spec.minutes, purpose: spec.purpose, talk: spec.talk(ctx), transition: spec.transition };
  });
}
