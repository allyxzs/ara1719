// web.rs — trilingual page + pure routing. 127.0.0.1 only, stdlib only.
use crate::nucleo::{assess, demo_result, to_json};

pub const PORTA_PADRAO: u16 = 17190;

pub fn pagina_html() -> &'static str {
    PAGE
}

/// Returns (status, content-type, body).
pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina_html().to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"ara1719\",\"porta\":{}}}", PORTA_PADRAO),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            to_json(&demo_result()),
        ),
        ("POST", "/api/assess") => match assess(body) {
            Ok(a) => (200, "application/json; charset=utf-8", to_json(&a)),
            Err(e) => (
                400,
                "application/json; charset=utf-8",
                format!("{{\"ok\":false,\"error\":\"{}\"}}", e),
            ),
        },
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"ok\":false,\"error\":\"not found\"}".to_string(),
        ),
    }
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1719 · Injury Prevention Checklist</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 15% -10%,#facc1533,transparent),radial-gradient(800px 480px at 95% 0%,#1e293b,transparent),#070b12;color:#e5edf7}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,4.5vw,46px);margin:4px 0}h1 .num{color:#facc15}
.sub{color:#a8b8cc;max-width:720px;line-height:1.5}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#cbd5e1;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.active{background:#facc15;color:#0b1017}
.layout{margin-top:20px}.layout{display:grid;grid-template-columns:minmax(260px,360px) 1fr;gap:20px}.hero{text-align:center}.checks{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.card{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.13);border-radius:24px;padding:22px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35);margin-bottom:20px}
.hero-svg{width:min(320px,80vw);height:auto}.hero-svg.wide{width:min(640px,92vw)}
.stats{display:flex;flex-wrap:wrap;gap:10px;justify-content:center;margin-top:14px}
.stat{background:rgba(0,0,0,.28);border:1px solid #facc1566;border-radius:16px;padding:10px 16px;min-width:104px}
.stat b{display:block;font-size:22px;color:#facc15}.stat span{color:#a8b8cc;font-size:12px}
form{display:grid;gap:14px}.field{display:grid;gap:7px;font-weight:650;color:#dbe7f5}
select,input[type=number]{background:#0d1522;color:#e5edf7;border:1px solid rgba(255,255,255,.2);border-radius:13px;padding:11px 13px;font-size:16px;width:100%}
input[type=range]{flex:1;accent-color:#facc15}.range-row{display:flex;gap:12px;align-items:center}
output{font-size:20px;font-weight:800;color:#facc15;min-width:44px;text-align:right}
.checks{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px}
.check{display:flex;gap:10px;align-items:center;background:rgba(0,0,0,.25);border:1px solid rgba(255,255,255,.13);border-radius:14px;padding:11px 13px;cursor:pointer}
.check input{width:19px;height:19px;accent-color:#facc15}
.actions{display:flex;flex-wrap:wrap;gap:10px}
button.primary,button#demo-btn{border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;font-size:15px}
button.primary{background:#facc15;color:#0b1017;border:0}
button#demo-btn{background:transparent;color:#e5edf7;border:1px solid rgba(255,255,255,.3)}
.result{display:grid;gap:10px}
.rrow{background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.1);border-radius:16px;padding:12px 15px}
.rrow b{color:#facc15;display:block;font-size:13px;text-transform:uppercase;letter-spacing:.06em;margin-bottom:4px}
.rrow .big{font-size:30px;font-weight:850}
.rrow ul{margin:4px 0;padding-left:19px;line-height:1.55}
.muted{color:#a8b8cc;line-height:1.55}
.warn{border-color:#facc1588}
footer{color:#7d90a8;font-size:13px;text-align:center;margin-top:8px}
@media(max-width:820px){.layout,.grid2{grid-template-columns:1fr}}
</style></head>
<body><div class="wrap">
<header><div><div class="muted">ARA 1719 · 17xx Sport</div>
<h1><span class="num">1719</span> Injury Prevention Checklist</h1>
<p class="sub" data-i18n="subtitle">A shield panel for warm-up, load and warning signs — a readiness check before you train, not a diagnosis.</p></div>
<nav class="langs" aria-label="Language">
<button type="button" data-lang="en" class="active">EN</button>
<button type="button" data-lang="pt">PT</button>
<button type="button" data-lang="es">ES</button></nav></header>
<main class="layout"><section class="card hero"><svg viewBox="0 0 320 340" class="hero-svg" role="img" aria-label="shield"><path d="M160 18 L282 62 V168 C282 248 228 300 160 326 C92 300 38 248 38 168 V62 Z" fill="rgba(250,204,21,.10)" stroke="#facc15" stroke-width="7"/><path d="M160 52 L248 84 V166 C248 226 210 266 160 288 C110 266 72 226 72 166 V84 Z" fill="none" stroke="#facc15" stroke-width="3" opacity=".55"/><path d="M108 168 L148 208 L218 122" fill="none" stroke="#facc15" stroke-width="17" stroke-linecap="round" stroke-linejoin="round"/></svg>
<h2 data-i18n="heroTitle">Shield warm-up panel</h2>
<p class="muted" data-i18n="heroText">The shield fills as the basics get checked: sleep, load, warm-up, gear.</p>
<div class="stats"><div class="stat"><b>0–100</b><span>readiness</span></div><div class="stat"><b>8 checks</b><span>sleep → gear</span></div><div class="stat"><b>EN/PT/ES</b><span>trilingual</span></div></div></section><div><section class="card"><h2 data-i18n="formTitle">Plan it</h2>
<form id="form"><label class="field"><span data-i18n="f_sleepHours">Sleep last night (h)</span><input type="number" id="sleepHours" value="7" min="0" max="14" step="0.5"></label>
<label class="field"><span data-i18n="f_painLevel">Pain right now (0–10)</span><span class="range-row"><input type="range" id="painLevel" value="2" min="0" max="10" step="1"><output id="painLevel-out">2</output></span></label>
<label class="field"><span data-i18n="f_loadIncreasePct">Load increase this week (%)</span><input type="number" id="loadIncreasePct" value="8" min="-50" max="100" step="1"></label>
<label class="field"><span data-i18n="f_daysSinceRest">Days since a rest day</span><input type="number" id="daysSinceRest" value="3" min="0" max="30" step="1"></label><div class="checks"><label class="check"><input type="checkbox" id="warmupDone" checked><span data-i18n="f_warmupDone">Warm-up planned/done</span></label>
<label class="check"><input type="checkbox" id="footwearOk" checked><span data-i18n="f_footwearOk">Footwear/gear checked</span></label>
<label class="check"><input type="checkbox" id="surfaceOk"><span data-i18n="f_surfaceOk">Surface/route checked</span></label>
<label class="check"><input type="checkbox" id="hydrated" checked><span data-i18n="f_hydrated">Hydrated and fueled</span></label></div>
<div class="actions"><button type="submit" class="primary" data-i18n="run">Calculate</button>
<button type="button" id="demo-btn" data-i18n="demo">Load demo</button></div></form></section><section class="card"><h2 data-i18n="result">Result</h2>
<div id="result" class="result"><p class="muted" data-i18n="waiting">Your plan will appear here.</p></div></section></div></main>
<section class="card warn"><h2 data-i18n="disclaimerTitle">Honest limits</h2>
<p class="muted" data-i18n="disclaimer">NOT medical advice. This checklist cannot diagnose, treat or clear you to train. Pain that is sharp, worsening, swollen, unstable or alters how you move — or any chest pain, breathlessness or dizziness — needs a qualified health professional, urgently when severe.</p></section>
<footer data-i18n="footer">ARA 1719</footer></div>
<script>
var I18N = {"en":{"subtitle":"A shield panel for warm-up, load and warning signs — a readiness check before you train, not a diagnosis.","heroTitle":"Shield warm-up panel","heroText":"The shield fills as the basics get checked: sleep, load, warm-up, gear.","formTitle":"Plan it","run":"Calculate","demo":"Load demo","result":"Result","waiting":"Your plan will appear here.","disclaimerTitle":"Honest limits","disclaimer":"NOT medical advice. This checklist cannot diagnose, treat or clear you to train. Pain that is sharp, worsening, swollen, unstable or alters how you move — or any chest pain, breathlessness or dizziness — needs a qualified health professional, urgently when severe.","footer":"ARA 1719 · local only on 127.0.0.1:17190 · no account, no telemetry","f_sleepHours":"Sleep last night (h)","f_painLevel":"Pain right now (0–10)","f_loadIncreasePct":"Load increase this week (%)","f_daysSinceRest":"Days since a rest day","f_warmupDone":"Warm-up planned/done","f_footwearOk":"Footwear/gear checked","f_surfaceOk":"Surface/route checked","f_hydrated":"Hydrated and fueled","r_score":"Readiness score","r_band":"Band","r_flags":"Warning flags","r_warmupPlan":"Warm-up plan","r_recommendation":"Recommendation","r_disclaimer":"Disclaimer"},"pt":{"subtitle":"Um painel-escudo para aquecimento, carga e sinais de alerta — uma checagem de prontidão antes de treinar, não um diagnóstico.","heroTitle":"Painel-escudo de aquecimento","heroText":"O escudo se preenche conforme o básico é checado: sono, carga, aquecimento, equipamento.","formTitle":"Planeje","run":"Calcular","demo":"Carregar demo","result":"Resultado","waiting":"Seu plano aparece aqui.","disclaimerTitle":"Limites honestos","disclaimer":"NÃO é orientação médica. Este checklist não diagnostica, trata nem libera você para treinar. Dor aguda, crescente, com inchaço, instabilidade ou que muda seu movimento — ou dor no peito, falta de ar ou tontura — precisa de um profissional de saúde qualificado, com urgência quando grave.","footer":"ARA 1719 · só local em 127.0.0.1:17190 · sem conta, sem telemetria","f_sleepHours":"Sono da noite passada (h)","f_painLevel":"Dor agora (0–10)","f_loadIncreasePct":"Aumento de carga na semana (%)","f_daysSinceRest":"Dias desde um descanso","f_warmupDone":"Aquecimento planejado/feito","f_footwearOk":"Calçado/equipamento checado","f_surfaceOk":"Superfície/rota checada","f_hydrated":"Hidratado e alimentado","r_score":"Pontuação de prontidão","r_band":"Faixa","r_flags":"Sinais de alerta","r_warmupPlan":"Plano de aquecimento","r_recommendation":"Recomendação","r_disclaimer":"Aviso"},"es":{"subtitle":"Un panel escudo para calentamiento, carga y señales de alerta: una revisión de preparación antes de entrenar, no un diagnóstico.","heroTitle":"Panel escudo de calentamiento","heroText":"El escudo se llena a medida que se revisa lo básico: sueño, carga, calentamiento, equipo.","formTitle":"Planifícalo","run":"Calcular","demo":"Cargar demo","result":"Resultado","waiting":"Tu plan aparecerá aquí.","disclaimerTitle":"Límites honestos","disclaimer":"NO es consejo médico. Esta lista no diagnostica, trata ni te autoriza a entrenar. Un dolor agudo, creciente, con hinchazón, inestabilidad o que cambia tu movimiento — o dolor en el pecho, falta de aire o mareo — necesita un profesional de salud cualificado, con urgencia si es grave.","footer":"ARA 1719 · solo local en 127.0.0.1:17190 · sin cuenta, sin telemetría","f_sleepHours":"Sueño de anoche (h)","f_painLevel":"Dolor ahora (0–10)","f_loadIncreasePct":"Aumento de carga esta semana (%)","f_daysSinceRest":"Días desde un descanso","f_warmupDone":"Calentamiento planeado/hecho","f_footwearOk":"Calzado/equipo revisado","f_surfaceOk":"Superficie/ruta revisada","f_hydrated":"Hidratado y alimentado","r_score":"Puntuación de preparación","r_band":"Franja","r_flags":"Señales de alerta","r_warmupPlan":"Plan de calentamiento","r_recommendation":"Recomendación","r_disclaimer":"Aviso"}};
var lang = localStorage.getItem("ara1719-lang") || "en";
if (!I18N[lang]) lang = "en";
function t(k) { return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(l) {
  lang = l; localStorage.setItem("ara1719-lang", l);
  document.documentElement.lang = l === "pt" ? "pt-BR" : l;
  document.querySelectorAll("[data-i18n]").forEach(function(el) { el.textContent = t(el.getAttribute("data-i18n")); });
  document.querySelectorAll("[data-lang]").forEach(function(b) { b.classList.toggle("active", b.getAttribute("data-lang") === l); });
}
document.querySelectorAll("[data-lang]").forEach(function(b) {
  b.addEventListener("click", function() { applyLang(b.getAttribute("data-lang")); });
});
document.querySelectorAll("input[type=range]").forEach(function(r) {
  r.addEventListener("input", function() { var o = document.getElementById(r.id + "-out"); if (o) o.textContent = r.value; });
});
function esc(s) { return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;"); }
function fmtVal(v) {
  if (Array.isArray(v)) {
    if (!v.length) return "—";
    if (typeof v[0] === "object") return "<ul>" + v.map(function(it) {
      return "<li>" + Object.keys(it).map(function(k) { return esc(it[k]); }).join(" · ") + "</li>";
    }).join("") + "</ul>";
    return esc(v.join(", "));
  }
  if (v && typeof v === "object") return "<ul>" + Object.keys(v).map(function(k) {
    return "<li>" + esc(k) + ": " + esc(v[k]) + "</li>"; }).join("") + "</ul>";
  return esc(v);
}
function render(obj) {
  var html = "";
  Object.keys(obj).forEach(function(k) {
    if (k === "agent") return;
    var big = (k === "score" || k === "totalMinutes") ? ' class="big"' : "";
    html += '<div class="rrow"><b>' + esc(t("r_" + k)) + "</b><div" + big + ">" + fmtVal(obj[k]) + "</div></div>";
  });
  document.getElementById("result").innerHTML = html;
}
function payload() {
  var data = {};
  document.querySelectorAll("#form select").forEach(function(el) { data[el.id] = el.value; });
  document.querySelectorAll("#form input[type=number], #form input[type=range]").forEach(function(el) { data[el.id] = parseFloat(el.value); });
  document.querySelectorAll("#form input[type=checkbox]").forEach(function(el) {
    var g = el.getAttribute("data-group");
    if (g) { if (!data[g]) data[g] = []; if (el.checked) data[g].push(el.getAttribute("data-value")); }
    else data[el.id] = el.checked;
  });
  return data;
}
document.getElementById("form").addEventListener("submit", function(ev) {
  ev.preventDefault();
  fetch("/api/assess", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(payload()) })
    .then(function(r) { return r.json(); }).then(render)
    .catch(function(e) { document.getElementById("result").textContent = String(e); });
});
document.getElementById("demo-btn").addEventListener("click", function() {
  fetch("/api/demo").then(function(r) { return r.json(); }).then(render);
});
applyLang(lang);
</script></body></html>
"##;
