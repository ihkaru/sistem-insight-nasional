import type { DtsenPriorityVillageRow } from "./welfare-live-types";
import {
  buildFillExpression,
  computeColorScale,
  getMetricValue,
  type DtsenMapMetricId,
  type SlsFeatureInfo,
} from "./dtsen-map-helpers";

export interface MempawahMapCallbacks {
  getVillageByCode: (code: string) => DtsenPriorityVillageRow | undefined;
  onHoverText: (text: string | null) => void;
  onPickFeature: (desaCode: string, sls: SlsFeatureInfo | null) => void;
}

export function mountMempawahVectorLayers(
  map: any,
  desaFc: any,
  kecFc: any,
  villages: DtsenPriorityVillageRow[],
  activeMetric: DtsenMapMetricId
): void {
  const styleLayers = map.getStyle()?.layers ?? [];
  const firstSymbol = styleLayers.find((l: any) => l.type === "symbol")?.id;

  if (!map.getSource("desa-src")) {
    map.addSource("desa-src", {
      type: "geojson",
      data: desaFc,
      promoteId: "iddesa",
      tolerance: 0.45,
    });
  }
  if (!map.getSource("kec-src")) {
    map.addSource("kec-src", {
      type: "geojson",
      data: kecFc,
      promoteId: "idkec",
      tolerance: 0.5,
    });
  }
  if (!map.getSource("sls-src")) {
    map.addSource("sls-src", {
      type: "geojson",
      data: { type: "FeatureCollection", features: [] },
      promoteId: "idsubsls",
      tolerance: 0.3,
    });
  }

  const { stops } = computeColorScale(villages, activeMetric);
  if (!map.getLayer("desa-fill")) {
    map.addLayer(
      {
        id: "desa-fill",
        type: "fill",
        source: "desa-src",
        paint: {
          "fill-color": buildFillExpression(activeMetric, stops),
          "fill-opacity": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            0.86,
            ["boolean", ["feature-state", "hover"], false],
            0.82,
            0.7,
          ],
        },
      },
      firstSymbol
    );
  }
  if (!map.getLayer("desa-line")) {
    map.addLayer(
      {
        id: "desa-line",
        type: "line",
        source: "desa-src",
        paint: {
          "line-color": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            "#0f172a",
            "#ffffff",
          ],
          "line-width": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            2.4,
            0.85,
          ],
        },
      },
      firstSymbol
    );
  }
  if (!map.getLayer("kec-line")) {
    map.addLayer(
      {
        id: "kec-line",
        type: "line",
        source: "kec-src",
        paint: { "line-color": "#334155", "line-width": 1.6, "line-opacity": 0.72 },
      },
      firstSymbol
    );
  }
  if (!map.getLayer("sls-fill")) {
    map.addLayer(
      {
        id: "sls-fill",
        type: "fill",
        source: "sls-src",
        paint: {
          "fill-color": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            "#0369a1",
            ["boolean", ["feature-state", "hover"], false],
            "#0ea5e9",
            "#0284c7",
          ],
          "fill-opacity": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            0.42,
            ["boolean", ["feature-state", "hover"], false],
            0.3,
            0.1,
          ],
        },
      },
      firstSymbol
    );
  }
  if (!map.getLayer("sls-line")) {
    map.addLayer(
      {
        id: "sls-line",
        type: "line",
        source: "sls-src",
        paint: {
          "line-color": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            "#0c4a6e",
            "#0369a1",
          ],
          "line-width": [
            "case",
            ["boolean", ["feature-state", "selected"], false],
            2.2,
            1.15,
          ],
          "line-dasharray": [2, 1.5],
        },
      },
      firstSymbol
    );
  }
}

export function applyMetricStates(
  map: any,
  villages: DtsenPriorityVillageRow[],
  activeMetric: DtsenMapMetricId
): void {
  if (!map.getSource("desa-src")) return;
  const { stops } = computeColorScale(villages, activeMetric);
  for (const v of villages) {
    map.setFeatureState(
      { source: "desa-src", id: v.bps_code },
      { metricVal: getMetricValue(v, activeMetric) }
    );
  }
  if (map.getLayer("desa-fill")) {
    map.setPaintProperty(
      "desa-fill",
      "fill-color",
      buildFillExpression(activeMetric, stops)
    );
  }
}

export function bindMempawahMapEvents(
  map: any,
  cb: MempawahMapCallbacks
): void {
  let hoveredDesaId: string | null = null;
  let hoveredSlsId: string | null = null;

  map.on("mousemove", "desa-fill", (e: any) => {
    const f = e.features?.[0];
    if (!f || !map.getSource("desa-src")) return;
    const id = String(f.properties?.iddesa ?? f.id ?? "");
    if (!id) return;
    if (hoveredDesaId && hoveredDesaId !== id) {
      map.setFeatureState({ source: "desa-src", id: hoveredDesaId }, { hover: false });
    }
    hoveredDesaId = id;
    map.setFeatureState({ source: "desa-src", id }, { hover: true });
    map.getCanvas().style.cursor = "pointer";
    const row = cb.getVillageByCode(id);
    cb.onHoverText(
      row
        ? `${row.desa} (${row.kecamatan}) · ${row.keluarga.toLocaleString("id-ID")} KK Desil 1`
        : (f.properties?.nmdesa ?? null)
    );
  });

  map.on("mouseleave", "desa-fill", () => {
    if (hoveredDesaId && map.getSource("desa-src")) {
      map.setFeatureState({ source: "desa-src", id: hoveredDesaId }, { hover: false });
      hoveredDesaId = null;
    }
    map.getCanvas().style.cursor = "";
    cb.onHoverText(null);
  });

  map.on("click", "desa-fill", (e: any) => {
    const f = e.features?.[0];
    const id = String(f?.properties?.iddesa ?? f?.id ?? "");
    if (!id) return;

    let slsInfo: SlsFeatureInfo | null = null;
    if (map.getLayer("sls-fill")) {
      const slsHit = map.queryRenderedFeatures(e.point, { layers: ["sls-fill"] })?.[0];
      if (slsHit?.properties?.idsubsls) {
        slsInfo = {
          idsubsls: String(slsHit.properties.idsubsls),
          nmsls: String(slsHit.properties.nmsls || slsHit.properties.idsls || "SLS"),
          nmdesa: String(slsHit.properties.nmdesa || ""),
          nmkec: String(slsHit.properties.nmkec || ""),
          kk: Number(slsHit.properties.kk ?? 0),
          btt: Number(slsHit.properties.btt ?? 0),
          usaha: Number(slsHit.properties.usaha ?? 0),
        };
      }
    }

    const row = cb.getVillageByCode(id);
    if (slsInfo) {
      cb.onHoverText(
        `${slsInfo.nmsls} (${row?.desa ?? slsInfo.nmdesa}) · ${slsInfo.kk.toLocaleString("id-ID")} KK · ${slsInfo.usaha.toLocaleString("id-ID")} usaha`
      );
    } else if (row) {
      cb.onHoverText(
        `${row.desa} (${row.kecamatan}) · ${row.keluarga.toLocaleString("id-ID")} KK Desil 1`
      );
    }
    cb.onPickFeature(id, slsInfo);
  });

  map.on("mousemove", "sls-fill", (e: any) => {
    const f = e.features?.[0];
    if (!f || !map.getSource("sls-src")) return;
    const id = String(f.properties?.idsubsls ?? f.id ?? "");
    if (!id) return;
    if (hoveredSlsId && hoveredSlsId !== id) {
      map.setFeatureState({ source: "sls-src", id: hoveredSlsId }, { hover: false });
    }
    hoveredSlsId = id;
    map.setFeatureState({ source: "sls-src", id }, { hover: true });
    cb.onHoverText(
      `${f.properties?.nmsls || "SLS"} · ${Number(f.properties?.kk ?? 0).toLocaleString("id-ID")} KK · ${Number(f.properties?.usaha ?? 0).toLocaleString("id-ID")} usaha (Wilkerstat 2026)`
    );
  });

  map.on("mouseleave", "sls-fill", () => {
    if (hoveredSlsId && map.getSource("sls-src")) {
      map.setFeatureState({ source: "sls-src", id: hoveredSlsId }, { hover: false });
      hoveredSlsId = null;
    }
  });
}
