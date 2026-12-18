//! ARA 1791 Ticket and Matchday Planner — matchday travel, gates and budget planner. Standard library only.
pub const PORT: u16 = 17910;
pub const ACCENT: &str = "#38bdf8";
pub const FIELDS: &[(&str, f64, bool, f64)] = &[("minutes",120.0,true,0.3),("cost",80.0,true,0.3),("buffer_min",60.0,false,0.25),("comfort",10.0,false,0.15)];
pub const VERDICTS: &[(&str, &str, &str)] = &[("Smooth matchday","Dia de jogo tranquilo","Día de partido tranquilo"),("Workable, watch the clock","Viável, olho no relógio","Viable, ojo al reloj"),("Tight or pricey","Apertado ou caro","Ajustado o caro")];
#[derive(Clone, Debug)]
pub struct Item { pub name: String, pub vals: Vec<f64> }
#[derive(Clone, Debug)]
pub struct Row { pub name: String, pub score: f64, pub verdict: String }
#[derive(Clone, Debug)]
pub struct Summary { pub count: usize, pub average: f64, pub best: String, pub rows: Vec<Row>, pub totals: Vec<f64> }
pub fn score(vals: &[f64]) -> f64 {
    let mut s = 0.0;
    for (i, (_, mx, inv, w)) in FIELDS.iter().enumerate() {
        let v = (vals.get(i).copied().unwrap_or(0.0).clamp(0.0, *mx)) / mx;
        s += w * if *inv { 1.0 - v } else { v };
    }
    (s * 10000.0).round() / 100.0
}
pub fn verdict(score: f64, lang: &str) -> &'static str {
    let v = if score >= 70.0 { &VERDICTS[0] } else if score >= 45.0 { &VERDICTS[1] } else { &VERDICTS[2] };
    match lang { "pt" => v.1, "es" => v.2, _ => v.0 }
}
pub fn summarize(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() { return Err("items must not be empty".into()); }
    let mut rows = Vec::new(); let mut totals = vec![0.0; FIELDS.len()];
    for it in items {
        if it.name.trim().is_empty() { return Err("item name must not be empty".into()); }
        if it.vals.len() != FIELDS.len() || it.vals.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(format!("item {} needs non-negative numeric fields", it.name));
        }
        for (i, v) in it.vals.iter().enumerate() { totals[i] += v; }
        let sc = score(&it.vals);
        rows.push(Row { name: it.name.clone(), score: sc, verdict: verdict(sc, "en").into() });
    }
    rows.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let average = ((rows.iter().map(|r| r.score).sum::<f64>() / rows.len() as f64) * 100.0).round() / 100.0;
    Ok(Summary { count: rows.len(), average, best: rows[0].name.clone(), rows,
        totals: totals.iter().map(|t| (t * 100.0).round() / 100.0).collect() })
}
pub fn demo_items() -> Vec<Item> { vec![Item{name:"Metro + walk".into(),vals:vec![55.0,12.0,35.0,7.0]},Item{name:"Bus direct".into(),vals:vec![70.0,8.0,20.0,6.0]},Item{name:"Taxi to Gate C".into(),vals:vec![35.0,48.0,45.0,9.0]},Item{name:"Bike + park".into(),vals:vec![40.0,2.0,30.0,5.0]}] }
fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.rows.iter().map(|r| format!(
        "{{\"name\":\"{}\",\"score\":{:.2},\"verdict\":\"{}\"}}", esc(&r.name), r.score, esc(&r.verdict))).collect();
    let totals: Vec<String> = FIELDS.iter().zip(&s.totals).map(|(f, t)| format!("\"{}\":{:.2}", f.0, t)).collect();
    format!("{{\"count\":{},\"average\":{:.2},\"best\":\"{}\",\"items\":[{}],\"totals\":{{{}}}}}",
        s.count, s.average, esc(&s.best), rows.join(","), totals.join(","))
}
/// Minimal JSON reader for {"items":[{"name":..,"field":number}]}.
pub fn parse_items(text: &str) -> Result<Vec<Item>, String> {
    let bytes = text.as_bytes(); let mut items = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            // find matching close (objects here are flat)
            let mut depth = 0; let mut j = i; let mut in_str = false; let mut esc_c = false;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if in_str { if esc_c { esc_c = false; } else if c == '\\' { esc_c = true; } else if c == '"' { in_str = false; } }
                else if c == '"' { in_str = true; } else if c == '{' { depth += 1; }
                else if c == '}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            let obj = &text[i..=j.min(text.len() - 1)];
            if obj.contains("\"items\"") { i += 1; continue; }
            if let Some(name) = json_string(obj, "name") {
                let mut vals = Vec::new();
                for (k, _, _, _) in FIELDS {
                    vals.push(json_number(obj, k).ok_or_else(|| format!("missing numeric field {}", k))?);
                }
                items.push(Item { name, vals });
            }
            i = j + 1;
        } else { i += 1; }
    }
    if items.is_empty() { return Err("no items found in JSON".into()); }
    Ok(items)
}
fn json_string(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key); let start = obj.find(&pat)? + pat.len();
    let rest = &obj[start..]; let q = rest.find('"')?; let rest = &rest[q + 1..];
    let mut out = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' { out.push(chars.next()?); } else if c == '"' { return Some(out); } else { out.push(c); }
    }
    None
}
fn json_number(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key); let start = obj.find(&pat)? + pat.len();
    let rest = obj[start..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t' || c == '\n' || c == '\r');
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn chart_svg() -> String {
    let s = summarize(&demo_items()).unwrap();
    let h = 90 + s.rows.len() * 56; let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"{}\" viewBox=\"0 0 640 {}\"><rect width=\"640\" height=\"{}\" fill=\"#0b1020\"/><text x=\"24\" y=\"40\" fill=\"#ffffff\" font-size=\"22\" font-weight=\"800\">ARA 1791 — Ticket and Matchday Planner</text>\n", h, h, h);
    for (i, r) in s.rows.iter().enumerate() {
        let y = 70 + i * 56; let w = (r.score * 5.2) as i64;
        out += &format!("<text x=\"24\" y=\"{}\" fill=\"#e5e7eb\" font-size=\"16\">{}</text><rect x=\"24\" y=\"{}\" width=\"520\" height=\"16\" rx=\"8\" fill=\"#ffffff22\"/><rect x=\"24\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\" fill=\"{}\"/><text x=\"556\" y=\"{}\" fill=\"{}\" font-size=\"17\" font-weight=\"700\">{:.2}</text>\n",
            y + 18, r.name, y + 26, y + 26, w, ACCENT, y + 40, ACCENT, r.score);
    }
    out + "</svg>\n"
}
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1791 — Ticket and Matchday Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 500px at 80% -10%,#38bdf833,transparent),#0b1020;color:#e5e7eb}
.wrap{max-width:1080px;margin:0 auto;padding:24px 16px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4vw,42px);margin:4px 0}.slogan{color:#38bdf8;font-size:18px;margin:2px 0}
.sub{color:#94a3b8}.pill{background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:6px 14px;color:#cbd5e1}
.langs button{background:#ffffff10;color:#e5e7eb;border:1px solid #ffffff2e;border-radius:999px;padding:7px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#0b1020;border-color:#38bdf8}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px;margin-top:20px}
.card{background:linear-gradient(160deg,#ffffff14,#ffffff07);border:1px solid #ffffff22;border-radius:22px;padding:20px;backdrop-filter:blur(8px)}
.big{font-size:52px;font-weight:800;color:#38bdf8;line-height:1}
textarea{width:100%;min-height:210px;background:#0f172acc;color:#e5e7eb;border:1px solid #ffffff2a;border-radius:14px;padding:12px;font-family:ui-monospace,monospace}
.btn{background:#38bdf8;color:#0b1020;border:0;border-radius:999px;padding:11px 22px;font-weight:800;cursor:pointer;margin:10px 8px 0 0}
.btn.ghost{background:#ffffff12;color:#e5e7eb;border:1px solid #ffffff2e}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:10px 0;border-bottom:1px solid #ffffff14}
.bar{height:9px;background:#ffffff18;border-radius:99px;overflow:hidden}.bar i{display:block;height:100%;background:linear-gradient(90deg,#38bdf8,#ffffff88)}
footer{color:#94a3b8;margin-top:26px}svg{width:100%;height:auto}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 1791 · turnstile ticket stub</span><h1 data-i="title"></h1>
<p class="slogan" data-i="slogan"></p><p class="sub" data-i="sub"></p></div>
<nav class="langs"><button data-lang="en">EN</button> <button data-lang="pt">PT</button> <button data-lang="es">ES</button></nav></header>
<section class="card"><h2 data-i="hero"></h2><svg viewBox="0 0 640 360" role="img"><rect x="60" y="70" width="520" height="180" rx="24" fill="none" stroke="#38bdf8" stroke-width="4" stroke-dasharray="10 8"/><line x1="450" y1="70" x2="450" y2="250" stroke="#38bdf8" stroke-width="3" stroke-dasharray="4 8"/><circle cx="150" cy="160" r="46" fill="none" stroke="#38bdf8" stroke-width="5"/><path d="M150 160 L150 122 M150 160 L182 176" stroke="#38bdf8" stroke-width="5" stroke-linecap="round"/><text x="480" y="150" fill="#38bdf8" font-size="34" font-weight="700">GATE C</text><text x="480" y="195" fill="#cbd5e1" font-size="20">ROW 12 · SEAT 7</text></svg></section>
<div class="grid">
<section class="card"><h2 data-i="input"></h2><textarea id="inp">{
 &quot;items&quot;: [
  {
   &quot;name&quot;: &quot;Metro + walk&quot;,
   &quot;minutes&quot;: 55,
   &quot;cost&quot;: 12,
   &quot;buffer_min&quot;: 35,
   &quot;comfort&quot;: 7
  },
  {
   &quot;name&quot;: &quot;Bus direct&quot;,
   &quot;minutes&quot;: 70,
   &quot;cost&quot;: 8,
   &quot;buffer_min&quot;: 20,
   &quot;comfort&quot;: 6
  },
  {
   &quot;name&quot;: &quot;Taxi to Gate C&quot;,
   &quot;minutes&quot;: 35,
   &quot;cost&quot;: 48,
   &quot;buffer_min&quot;: 45,
   &quot;comfort&quot;: 9
  },
  {
   &quot;name&quot;: &quot;Bike + park&quot;,
   &quot;minutes&quot;: 40,
   &quot;cost&quot;: 2,
   &quot;buffer_min&quot;: 30,
   &quot;comfort&quot;: 5
  }
 ]
}</textarea>
<button class="btn" id="run" data-i="run"></button><button class="btn ghost" id="demo" data-i="demo"></button></section>
<section class="card"><h2 data-i="results"></h2><div id="out"></div></section>
</div><footer data-i="footer"></footer></div>
<script>
var I18N={"en": {"sub": "Local and private · 127.0.0.1 only", "demo": "Load demo", "run": "Run plan", "input": "Items (JSON)", "results": "Results", "score": "Score", "average": "Average", "best": "Best", "items": "Items", "empty": "Run the demo or paste your JSON.", "footer": "Zero dependencies · no network · your data stays on this machine", "hero": "At a glance", "title": "Ticket and Matchday Planner", "slogan": "Leave on time, enter calm, stay on budget."}, "pt": {"sub": "Local e privado · só 127.0.0.1", "demo": "Carregar demo", "run": "Executar plano", "input": "Itens (JSON)", "results": "Resultados", "score": "Nota", "average": "Média", "best": "Melhor", "items": "Itens", "empty": "Execute a demo ou cole seu JSON.", "footer": "Zero dependências · sem rede · seus dados ficam nesta máquina", "hero": "Resumo visual", "title": "Planejador de Ingresso e Dia de Jogo", "slogan": "Saia na hora, entre tranquilo, fique no orçamento."}, "es": {"sub": "Local y privado · solo 127.0.0.1", "demo": "Cargar demo", "run": "Ejecutar plan", "input": "Elementos (JSON)", "results": "Resultados", "score": "Nota", "average": "Media", "best": "Mejor", "items": "Elementos", "empty": "Ejecuta la demo o pega tu JSON.", "footer": "Cero dependencias · sin red · tus datos quedan en esta máquina", "hero": "Resumen visual", "title": "Planificador de Entradas y Día de Partido", "slogan": "Sal a tiempo, entra tranquilo, cuida el presupuesto."}};
var lang=localStorage.getItem('ara1791-lang')||'en'; if(!I18N[lang]) lang='en';
function apply(l){lang=l;localStorage.setItem('ara1791-lang',l);document.documentElement.lang=l;
 document.querySelectorAll('[data-i]').forEach(function(e){e.textContent=I18N[l][e.getAttribute('data-i')]||'';});
 document.querySelectorAll('[data-lang]').forEach(function(b){b.className=b.getAttribute('data-lang')===l?'on':'';});
 if(!window._done) document.getElementById('out').textContent=I18N[l].empty;}
document.querySelectorAll('[data-lang]').forEach(function(b){b.onclick=function(){apply(b.getAttribute('data-lang'));};});
function render(d){window._done=true;var t=I18N[lang];var h='<div class="big">'+d.average+'</div><p>'+t.average+' · '+t.items+': '+d.count+' · '+t.best+': <b>'+d.best+'</b></p>';
 d.items.forEach(function(r){h+='<div class="row"><span>'+r.name+'</span><b>'+r.score+'</b></div><div class="bar"><i style="width:'+r.score+'%"></i></div><p class="sub">'+t.score+' · '+r.verdict+'</p>';});
 document.getElementById('out').innerHTML=h;}
document.getElementById('demo').onclick=function(){fetch('/api/demo').then(function(r){return r.json();}).then(render);};
document.getElementById('run').onclick=function(){fetch('/api/plan',{method:'POST',headers:{'Content-Type':'application/json'},body:document.getElementById('inp').value}).then(function(r){return r.json();}).then(function(d){if(d.error){document.getElementById('out').textContent=d.error;}else render(d);});};
apply(lang);
</script></body></html>"##;
