import "../css/app.css";
import { mount, type Component } from "svelte";
import { createInertiaApp } from "@inertiajs/svelte";

type PageModule = { default: Component<any> };

const pages = import.meta.glob<PageModule>("./pages/**/*.svelte", { eager: true });

createInertiaApp({
  resolve: (name) => {
    const mod = pages[`./pages/${name}.svelte`];
    if (!mod) throw new Error(`Halaman Inertia tidak ditemukan: ${name}`);
    return mod;
  },
  setup({ el, App, props }) {
    if (el) {
      mount(App, { target: el, props });
    }
  },
  progress: {
    color: "#0E4D58",
    showSpinner: false,
  },
});
