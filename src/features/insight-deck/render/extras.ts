import { REACTION_STORAGE_KEY } from "./reaction.ts";

/** Selectors by data attribute only. Pseudo-classes such as :focus-visible cannot be written inline. */
export const DECK_EXTRA_CSS = `
/* Interaksi dan aksesibilitas deck */
[data-deck-interactive] button:focus-visible,button[data-deck-interactive]:focus-visible,[data-deck-interactive] input:focus-visible{outline:3px solid var(--ink);outline-offset:3px}
[data-reaction-choice]:hover,[data-reaction-clear]:hover{background:var(--grey-1)!important}
[data-reaction-choice][aria-pressed="true"]{background:var(--ink)!important;color:var(--paper)!important}
[data-reaction-choice][aria-pressed="true"]::before{content:"\\25CF\\00a0"}
[data-reaction-copy]:hover,[data-deck-action="start-fullscreen"]:hover{background:var(--text-secondary)!important}
@media (max-width:900px){
.slide{overflow-y:auto}
.slide .canvas-card{height:auto;min-height:100vh;padding-bottom:14vh}
section.slide .canvas-card>div[style*="grid-template-rows"]{display:flex!important;flex-direction:column;gap:20px!important;padding-bottom:0!important}
section.slide .canvas-card>div[style*="grid-template-rows"]>div{min-height:auto!important}
section.slide [style*="font-family:var(--sans);font-weight:"]{font-size:36px!important}
section.slide :is(.nb,.multi,.row-val){font-size:28px!important}
section.slide .ink-block{margin:0 -5vw!important}
.slide.split .canvas-card{flex-direction:column}
.split-half{grid-template-columns:minmax(0,1fr)}
section.slide [style*="grid-template-columns"]:not(.h-bar-chart):not(.tl-row){grid-template-columns:minmax(0,1fr)!important}
.duo-compare,.kpi-row-4,.bar-towers,.stack-row{grid-template-columns:minmax(0,1fr)!important}
.duo-compare .vrule{display:none}
.kpi-row-4>.kpi-cell{border-left:0;padding-left:0}
.timeline-h::before{display:none}
.timeline-h .tl-row{grid-template-columns:minmax(0,1fr)!important;gap:2.4vh}
.timeline-h .th-node{justify-content:flex-start;gap:12px;align-items:flex-start}
.timeline-h .th-node .label{position:static;transform:none;width:auto!important;text-align:left}
section.slide :is(p,li,.lead,.body,.body-sm,.desc,.note,.sub,.layer-desc,.col-desc,.stat-note){font-size:16px!important;line-height:1.5!important;max-width:none!important}
section.slide :is(h1,h2){font-size:30px!important;line-height:1.12!important}
section.slide .t-meta,section.slide .t-cat,section.slide .tag{font-size:14px!important}
section.slide .chrome-min .l,section.slide .chrome-min .r{max-width:none}
}
@media (prefers-reduced-motion:reduce){*,*::before,*::after{animation-duration:.001ms!important;animation-iteration-count:1!important;transition-duration:.001ms!important;scroll-behavior:auto!important}#deck{transition:none!important}}
`;

const SCRIPT_BODY = `
(function(){
  var START_LABEL;
  var fsBtn=document.querySelector('[data-deck-action="start-fullscreen"]');
  var fsStatus=document.querySelector('[data-deck-fullscreen-status]');
  var idleText=fsStatus?fsStatus.textContent:'';
  function setStatus(t){if(fsStatus)fsStatus.textContent=t;}
  if(fsBtn){
    START_LABEL=fsBtn.textContent;
    fsBtn.addEventListener('click',function(){
      var el=document.documentElement;
      if(document.fullscreenElement){document.exitFullscreen();return;}
      if(!el.requestFullscreen){setStatus('Peramban ini tidak mendukung layar penuh. Tekan F11 atau tombol P untuk mode penyaji.');return;}
      el.requestFullscreen().catch(function(){setStatus('Layar penuh ditolak peramban. Tekan F11.');});
    });
    document.addEventListener('fullscreenchange',function(){
      var on=!!document.fullscreenElement;
      fsBtn.textContent=on?'Keluar dari layar penuh':START_LABEL;
      setStatus(on?'Layar penuh aktif. Tekan panah kanan untuk mulai.':idleText);
    });
  }
  document.addEventListener('keydown',function(e){
    var t=e.target;
    if(t&&t.closest&&t.closest('[data-deck-interactive]')&&(e.key===' '||e.key==='Enter'))e.stopPropagation();
  },false);
  var card=document.querySelector('[data-reaction-card]');
  if(!card)return;
  var KEY=__STORAGE_KEY__;
  var state={};
  var statusEl=card.querySelector('[data-reaction-status]');
  var storage=null;
  try{storage=window.localStorage;storage.getItem(KEY);}catch(err){storage=null;}
  function say(t){if(statusEl)statusEl.textContent=t;}
  function load(){if(!storage)return;try{state=JSON.parse(storage.getItem(KEY)||'{}')||{};}catch(err){state={};}}
  function save(){if(!storage)return false;try{storage.setItem(KEY,JSON.stringify(state));return true;}catch(err){return false;}}
  function paint(){
    card.querySelectorAll('[data-reaction-choice]').forEach(function(b){b.setAttribute('aria-pressed',state[b.dataset.q]===b.dataset.v?'true':'false');});
    card.querySelectorAll('[data-reaction-text]').forEach(function(i){i.value=state[i.dataset.q]||'';});
  }
  function buildLog(){
    var lines=[card.dataset.logTitle,'Data diambil: '+card.dataset.logDate,'Waktu salin: '+new Date().toISOString(),''];
    card.querySelectorAll('[data-reaction-question]').forEach(function(q,i){
      var v=state[q.dataset.reactionQuestion];
      lines.push((i+1)+'. '+q.dataset.qLabel+' '+(v?v:'(belum dijawab)'));
    });
    return lines.join('\\n');
  }
  function fallbackCopy(text){
    var ta=document.createElement('textarea');ta.value=text;ta.setAttribute('readonly','');ta.style.position='fixed';ta.style.opacity='0';
    document.body.appendChild(ta);ta.select();var ok=false;
    try{ok=document.execCommand('copy');}catch(err){ok=false;}
    document.body.removeChild(ta);return ok;
  }
  load();paint();
  if(!storage)say('Peramban memblokir penyimpanan lokal. Reaksi hanya berlaku selama halaman terbuka.');
  card.addEventListener('click',function(e){
    var choice=e.target.closest('[data-reaction-choice]');
    if(choice){
      state[choice.dataset.q]=state[choice.dataset.q]===choice.dataset.v?'':choice.dataset.v;
      paint();say(save()?'Reaksi tersimpan di peramban ini.':'Reaksi belum tersimpan, penyimpanan lokal tidak tersedia.');
      return;
    }
    if(e.target.closest('[data-reaction-clear]')){state={};if(storage){try{storage.removeItem(KEY);}catch(err){}}paint();say('Reaksi dihapus dari peramban ini.');return;}
    if(e.target.closest('[data-reaction-copy]')){
      var text=buildLog();
      var done=function(ok){say(ok?'Log reaksi disalin ke papan klip.':'Gagal menyalin. Salin teks secara manual dari kolom isian.');};
      if(navigator.clipboard&&navigator.clipboard.writeText){navigator.clipboard.writeText(text).then(function(){done(true);},function(){done(fallbackCopy(text));});}
      else{done(fallbackCopy(text));}
    }
  });
  card.addEventListener('input',function(e){
    var field=e.target.closest('[data-reaction-text]');
    if(!field)return;
    state[field.dataset.q]=field.value;
    say(save()?'Catatan tersimpan di peramban ini.':'Catatan belum tersimpan, penyimpanan lokal tidak tersedia.');
  });
})();
`;

export function buildDeckScript(): string {
  return SCRIPT_BODY.replace("__STORAGE_KEY__", JSON.stringify(REACTION_STORAGE_KEY));
}
