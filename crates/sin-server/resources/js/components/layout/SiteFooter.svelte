<script lang="ts">
  import { Link } from "@inertiajs/svelte";
</script>

<footer class="site-footer">
  <div class="site-footer-grid">
    <div class="site-footer-col">
      <strong class="site-footer-head">Sistem Insight Nasional</strong>
      <p class="site-footer-note">
        Platform analitik kebijakan &amp; tata kelola Satu Data Indonesia berarsitektur nasional.
        Saat ini terisi penuh pada wilayah percontohan <strong>Kabupaten Mempawah (61.02 / 6104)</strong>
        dan siap direplikasi lintas kabupaten/kota di Indonesia.
      </p>
      <p class="site-footer-note">
        Hanya menayangkan data agregat non-PII (UU 16/1997 &amp; UU 27/2022 PDP).
      </p>
    </div>

    <div class="site-footer-col">
      <strong class="site-footer-head">Cakupan Wilayah</strong>
      <ul>
        <li><Link href="/peta-situs">Peta Situs &amp; Hierarki 4 Tingkat</Link></li>
        <li><Link href="/?peran=semua">Beranda Kab. Mempawah</Link></li>
        <li><Link href="/kualitas-pertumbuhan">Kualitas Pertumbuhan (Nasional &amp; Mempawah)</Link></li>
        <li><Link href="/kesejahteraan">Dashboard 5+1 Kesejahteraan</Link></li>
        <li><Link href="/kebijakan">Aksi &amp; Kebijakan (5 Resep Prioritas)</Link></li>
        <li><Link href="/kebijakan/paparan">Paparan Kebijakan 15 Menit (9 Slide)</Link></li>
        <li><Link href="/insight/ringkasan-eksekutif-pimpinan?mode=paparan">Paparan Eksekutif Terpadu (Mode Slide)</Link></li>
      </ul>
    </div>

    <div class="site-footer-col">
      <strong class="site-footer-head">Jadwal &amp; Pelaksanaan</strong>
      <ul>
        <li><Link href="/timeline">Timeline &amp; Jadwal Terpadu</Link></li>
        <li><Link href="/timeline?sumber=calendar&tampilan=agenda">Agenda Jadwal Resmi (Kalender)</Link></li>
        <li><Link href="/peta-jalan">Ruang Kendali Peta Jalan</Link></li>
      </ul>
    </div>

    <div class="site-footer-col">
      <strong class="site-footer-head">Platform Nasional &amp; API</strong>
      <ul>
        <li><Link href="/api-docs">Dokumentasi API &amp; Registrasi API Key</Link></li>
        <li><a href="/api-docs/scalar">Referensi Interaktif OpenAPI 3.1 (Scalar)</a></li>
        <li><a href="/api/v1/openapi.json">Spesifikasi Mesin OpenAPI 3.1 JSON</a></li>
        <li><Link href="/arsitektur">Arsitektur FINOS CALM (L1/L2)</Link></li>
        <li><a href="/api/v1/growth-quality">JSON API Kualitas Pertumbuhan (RI &amp; Mempawah)</a></li>
        <li><a href="/api/v1/welfare">JSON API Kesejahteraan 5+1</a></li>
        <li><a href="/api/v1/macro-targets">JSON API Target Makro 2015–2030</a></li>
      </ul>
    </div>
  </div>
</footer>
