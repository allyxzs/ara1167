//! Trilingual page for ARA 1167 (EN default, PT, ES). Royal blue, bars hero.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1167 — Caregiver Diary</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#1d4ed8,transparent),radial-gradient(820px 520px at 112% 112%,#172554,transparent),#040a26;color:#eaf1ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(147,197,253,.12);border:1px solid rgba(147,197,253,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bfdbfe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2563eb,#38bdf8);color:#eff6ff;box-shadow:0 0 18px rgba(56,189,248,.55)}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#b9ccff;max-width:760px;line-height:1.55}
.card{background:rgba(37,99,235,.10);border:1px solid rgba(147,197,253,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.bars{display:flex;align-items:flex-end;gap:10px;min-height:300px;padding:18px 6px 0;border-bottom:2px solid rgba(147,197,253,.45)}
.col{flex:1 1 0;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:8px;cursor:pointer;background:none;border:0;color:inherit;padding:0}
.col .val{font-size:clamp(15px,2.6vw,24px);font-weight:800}
.col .bar{width:min(74px,82%);border-radius:14px 14px 4px 4px;background:linear-gradient(180deg,#38bdf8,#2563eb 60%,#1e3a8a);box-shadow:0 0 22px rgba(37,99,235,.45);transition:height .5s}
.col.strained .bar{background:linear-gradient(180deg,#a78bfa,#7c3aed 60%,#3b1470)}
.col.overload .bar{background:linear-gradient(180deg,#fb7185,#f43f5e 60%,#6d0f2b)}
.col.sel .bar{outline:3px solid #eaf1ff;outline-offset:2px}
.dates{display:flex;gap:10px;padding:8px 6px 0}.dates span{flex:1 1 0;min-width:0;text-align:center;color:#93b4ff;font-size:13px;overflow-wrap:anywhere}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;margin-top:18px}
.kpi{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(147,197,253,.25)}
.kpi small{color:#93b4ff;font-weight:700;letter-spacing:.06em;text-transform:uppercase}
.kpi b{font-size:42px;display:block;margin-top:6px}
.detail{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:14px}
.detail div{border-radius:18px;padding:14px;background:rgba(4,10,38,.55);border:1px solid rgba(147,197,253,.22)}
.detail b{font-size:30px;display:block;margin-top:4px}
.chip{display:inline-block;border-radius:999px;padding:8px 14px;margin:6px 6px 0 0;background:rgba(56,189,248,.16);border:1px solid rgba(56,189,248,.5);color:#dbeafe;font-weight:650}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(147,197,253,.35);background:#050f33;color:#eaf1ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#2563eb,#38bdf8);color:#eff6ff;cursor:pointer;margin-top:12px;box-shadow:0 0 20px rgba(37,99,235,.5)}
.note{color:#a9c2f5;font-size:14px;line-height:1.6;margin-top:16px}
.warn{border:1px solid rgba(251,191,36,.55);background:rgba(251,191,36,.10);border-radius:18px;padding:14px 18px;color:#fde68a;line-height:1.6;margin-top:18px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1167</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="week"></h2>
<div class="bars" id="bars"></div><div class="dates" id="dates"></div>
<div class="kpis" id="kpis"></div>
<h3><span data-i18n="daydetail"></span> — <span id="seldate">–</span></h3>
<div class="detail" id="detail"></div>
<h3 data-i18n="alerts"></h3><div id="alerts"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="summarize"></button><p id="msg" class="note"></p></section>
<p class="warn" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Caregiver Diary",subtitle:"A gentle daily diary for caregivers: sleep, fatigue, mood, symptoms and tasks, with a weekly trend and soft alerts — private and offline, on your machine only.",week:"Wellbeing bars, day by day",daydetail:"Selected day",sleep:"Sleep",fatigue:"Fatigue",mood:"Mood",symptoms:"Symptoms noted",tasks:"Tasks done",wellbeing:"Wellbeing",steady:"steady",watch:"watch",strained:"strained",overload:"overload",meanwell:"Mean wellbeing",meansleep:"Mean sleep",completion:"Tasks completed",trend:"Weekly trend",improving:"improving",stable:"stable",declining:"declining",alerts:"Gentle alerts",noalerts:"No gentle alerts this week. Keep resting when you can.",short_sleep:"Short sleep on 2+ nights — protect rest where possible",high_fatigue:"High fatigue on 2+ days — ask for a break or help",low_mood:"Low mood on 2+ days — talk to someone you trust",many_symptoms:"3+ symptoms noted in a day — consider medical advice",declining_trend:"Wellbeing trending down this week",tasks_piling_up:"Many tasks left undone — the list may be too big for one person",try:"Summarize your diary",tryhint:"Paste JSON like the example (entries with date, sleep, fatigue, mood, symptoms, tasks_done, tasks_total) and summarize locally.",summarize:"Summarize",limits:"Honest health note: this diary only organizes what you record. It does not diagnose anything and does not replace a health professional. If symptoms are worrying, persistent or getting worse, please seek medical care promptly.",ok:"Diary summarized.",err:"Invalid JSON or values.",hours:"h",best:"Best day",worst:"Hardest day",days:"days"},
pt:{title:"Diário de Cuidadores",subtitle:"Um diário diário gentil para quem cuida: sono, cansaço, humor, sintomas e tarefas, com tendência da semana e alertas suaves — privado e offline, só na sua máquina.",week:"Barras de bem-estar, dia a dia",daydetail:"Dia selecionado",sleep:"Sono",fatigue:"Cansaço",mood:"Humor",symptoms:"Sintomas anotados",tasks:"Tarefas feitas",wellbeing:"Bem-estar",steady:"estável",watch:"atenção",strained:"sobrecarregado",overload:"esgotamento",meanwell:"Bem-estar médio",meansleep:"Sono médio",completion:"Tarefas concluídas",trend:"Tendência da semana",improving:"melhorando",stable:"estável",declining:"caindo",alerts:"Alertas suaves",noalerts:"Sem alertas suaves esta semana. Continue descansando quando puder.",short_sleep:"Sono curto em 2+ noites — proteja o descanso quando der",high_fatigue:"Cansaço alto em 2+ dias — peça uma pausa ou ajuda",low_mood:"Humor baixo em 2+ dias — converse com alguém de confiança",many_symptoms:"3+ sintomas anotados num dia — considere orientação médica",declining_trend:"Bem-estar caindo nesta semana",tasks_piling_up:"Muitas tarefas por fazer — a lista pode ser grande demais para uma pessoa só",try:"Resuma seu diário",tryhint:"Cole JSON como o exemplo (entries com date, sleep, fatigue, mood, symptoms, tasks_done, tasks_total) e resuma localmente.",summarize:"Resumir",limits:"Ressalva honesta de saúde: este diário só organiza o que você anota. Ele não diagnostica nada e não substitui um profissional de saúde. Se os sintomas preocuparem, persistirem ou piorarem, procure atendimento médico sem demora.",ok:"Diário resumido.",err:"JSON ou valores inválidos.",hours:"h",best:"Melhor dia",worst:"Dia mais difícil",days:"dias"},
es:{title:"Diario de Cuidadores",subtitle:"Un diario diario amable para quienes cuidan: sueño, cansancio, ánimo, síntomas y tareas, con tendencia semanal y alertas suaves — privado y sin conexión, solo en tu máquina.",week:"Barras de bienestar, día a día",daydetail:"Día seleccionado",sleep:"Sueño",fatigue:"Cansancio",mood:"Ánimo",symptoms:"Síntomas anotados",tasks:"Tareas hechas",wellbeing:"Bienestar",steady:"estable",watch:"atención",strained:"sobrecargado",overload:"agotamiento",meanwell:"Bienestar medio",meansleep:"Sueño medio",completion:"Tareas completadas",trend:"Tendencia semanal",improving:"mejorando",stable:"estable",declining:"bajando",alerts:"Alertas suaves",noalerts:"Sin alertas suaves esta semana. Sigue descansando cuando puedas.",short_sleep:"Sueño corto en 2+ noches — protege el descanso cuando puedas",high_fatigue:"Cansancio alto en 2+ días — pide una pausa o ayuda",low_mood:"Ánimo bajo en 2+ días — habla con alguien de confianza",many_symptoms:"3+ síntomas anotados en un día — considera consejo médico",declining_trend:"Bienestar bajando esta semana",tasks_piling_up:"Muchas tareas sin hacer — la lista puede ser demasiado grande para una sola persona",try:"Resume tu diario",tryhint:"Pega JSON como el ejemplo (entries con date, sleep, fatigue, mood, symptoms, tasks_done, tasks_total) y resume localmente.",summarize:"Resumir",limits:"Nota honesta de salud: este diario solo organiza lo que anotas. No diagnostica nada y no sustituye a un profesional de salud. Si los síntomas preocupan, persisten o empeoran, busca atención médica sin demora.",ok:"Diario resumido.",err:"JSON o valores no válidos.",hours:"h",best:"Mejor día",worst:"Día más difícil",days:"días"}};
let lang=localStorage.getItem("ara1167-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data.series[sel];
 document.getElementById("bars").innerHTML=data.series.map((r,i)=>
  '<button class="col '+r.level+(i===sel?" sel":"")+'" data-i="'+i+'"><span class="val">'+r.wellbeing.toFixed(2)+'</span><span class="bar" style="height:'+Math.max(14,r.wellbeing*26)+'px"></span></button>').join("");
 document.getElementById("dates").innerHTML=data.series.map(r=>"<span>"+r.date.slice(5)+"</span>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("kpis").innerHTML=
  '<div class="kpi"><small>'+t.meanwell+'</small><b>'+data.mean_wellbeing.toFixed(2)+'</b>'+data.days+" "+t.days+'</div>'+
  '<div class="kpi"><small>'+t.meansleep+'</small><b>'+data.mean_sleep.toFixed(2)+t.hours+'</b>'+t.fatigue+" "+data.mean_fatigue.toFixed(2)+' · '+t.mood+" "+data.mean_mood.toFixed(2)+'</div>'+
  '<div class="kpi"><small>'+t.completion+'</small><b>'+data.completion_pct.toFixed(1)+'%</b>'+data.tasks_done+"/"+data.tasks_total+'</div>'+
  '<div class="kpi"><small>'+t.trend+'</small><b>'+t[data.trend]+'</b>'+(data.trend_delta>=0?"+":"")+data.trend_delta.toFixed(2)+' · '+t.best+" "+data.best_day.slice(5)+' · '+t.worst+" "+data.worst_day.slice(5)+'</div>';
 document.getElementById("seldate").textContent=d.date+" · "+t.wellbeing+" "+d.wellbeing.toFixed(2)+" ("+t[d.level]+")";
 document.getElementById("detail").innerHTML=
  [[t.sleep,d.sleep+t.hours],[t.fatigue,d.fatigue+" / 10"],[t.mood,d.mood+" / 10"],[t.symptoms,d.symptoms],[t.tasks,d.tasks_done+" / "+d.tasks_total]]
  .map(x=>'<div><small>'+x[0]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("alerts").innerHTML=data.alerts.length?
  data.alerts.map(a=>'<span class="chip">'+t[a]+'</span>').join(""):'<span class="chip">'+t.noalerts+'</span>';}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1167-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/summarize",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=data.series.length-1; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;sel=d.series.length-1;apply();});
document.getElementById("input").value=JSON.stringify({entries:[{date:"2026-12-17",sleep:7.5,fatigue:4,mood:7,symptoms:0,tasks_done:8,tasks_total:8}]},null,2);
apply();
</script></body></html>
"#;
