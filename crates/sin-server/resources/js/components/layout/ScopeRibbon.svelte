<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import Globe from "lucide-svelte/icons/globe";
  import ChevronRight from "lucide-svelte/icons/chevron-right";
  import Map from "lucide-svelte/icons/map";

  interface Props {
    activePath?: string;
    wide?: boolean;
  }

  let { activePath = "/", wide = false }: Props = $props();
</script>

<div class="scope-ribbon" aria-label="Hierarki Cakupan Wilayah Nasional ke Daerah">
  <div class="scope-ribbon-inner" class:is-wide={wide}>
    <div class="scope-crumbs">
      <span class="scope-pill is-national">
        <Globe size={12} />
        <span>Nasional · Indonesia</span>
      </span>
      <ChevronRight size={13} class="scope-sep" />
      <span class="scope-pill">Prov. Kalimantan Barat (61)</span>
      <ChevronRight size={13} class="scope-sep" />
      <span class="scope-pill is-active-locus">
        <strong>Kab. Mempawah (61.02 / 6104)</strong> · Wilayah Pantauan
      </span>
      <ChevronRight size={13} class="scope-sep" />
      <span class="scope-meta">9 Kec · 67 Desa/Kel</span>
    </div>

    <Link
      href="/peta-situs"
      class="scope-link {activePath === '/peta-situs' ? 'is-current' : ''}"
    >
      <Map size={13} />
      <span>Peta Situs &amp; Cakupan Wilayah</span>
    </Link>
  </div>
</div>
