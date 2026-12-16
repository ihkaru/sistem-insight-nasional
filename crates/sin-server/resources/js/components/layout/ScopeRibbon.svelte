<script lang="ts">
  import { Link } from "@inertiajs/svelte";

  interface Props {
    activePath?: string;
    wide?: boolean;
  }

  let { activePath = "/", wide = false }: Props = $props();
</script>

<div class="scope-ribbon" aria-label="Hierarki Cakupan Wilayah Nasional ke Daerah">
  <div class="scope-ribbon-inner" class:is-wide={wide}>
    <div class="scope-crumbs">
      <span class="scope-crumb">Nasional · Indonesia</span>
      <span class="scope-sep" aria-hidden="true">/</span>
      <span class="scope-crumb">Prov. Kalimantan Barat (61)</span>
      <span class="scope-sep" aria-hidden="true">/</span>
      <span class="scope-crumb is-active-locus">
        <strong>Kab. Mempawah (61.02 · 6104)</strong> · 9 Kec, 67 Desa/Kel
      </span>
    </div>

    <Link
      href="/peta-situs"
      class="scope-link {activePath === '/peta-situs' ? 'is-current' : ''}"
    >
      <span>Peta Situs &amp; Cakupan Wilayah</span>
    </Link>
  </div>
</div>
