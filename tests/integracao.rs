use ara1719::grafico::grafico_svg;
use ara1719::nucleo::{assess, demo_result, get_bool, get_f64, to_json};
use ara1719::web::{pagina_html, route};

const GOOD: &str = "{\"sleepHours\":8,\"painLevel\":0,\"loadIncreasePct\":5,\"daysSinceRest\":2,\"warmupDone\":true,\"footwearOk\":true,\"surfaceOk\":true,\"hydrated\":true}";

#[test]
fn demo_is_amber_with_flags() {
    let d = demo_result();
    assert_eq!(d.band, "amber");
    assert!(d.score >= 40 && d.score < 80, "score {}", d.score);
    assert!(d.flags.len() >= 3);
    assert!(to_json(&d).contains("Not medical advice"));
}

#[test]
fn perfect_day_is_green_100() {
    let a = assess(GOOD).unwrap();
    assert_eq!(a.score, 100);
    assert_eq!(a.band, "green");
}

#[test]
fn bad_day_is_red() {
    let a = assess("{\"sleepHours\":4.5,\"painLevel\":7,\"loadIncreasePct\":40,\"daysSinceRest\":9}").unwrap();
    assert_eq!(a.band, "red");
    assert!(a.flags.iter().any(|f| f.contains("Pain")));
}

#[test]
fn each_gap_deducts() {
    let base = assess(GOOD).unwrap().score;
    let no_warmup = assess(&GOOD.replace("\"warmupDone\":true", "\"warmupDone\":false")).unwrap();
    assert_eq!(base - no_warmup.score, 12);
}

#[test]
fn validation_rejects_out_of_range() {
    assert!(assess("{\"painLevel\":42}").is_err());
    assert!(assess("{\"sleepHours\":99}").is_err());
    assert!(assess("{\"daysSinceRest\":-1}").is_err());
}

#[test]
fn json_helpers_parse() {
    assert_eq!(get_f64("{\"a\": 3.5}", "a", 0.0), 3.5);
    assert_eq!(get_f64("{}", "a", 7.0), 7.0);
    assert!(get_bool("{\"b\": true}", "b", false));
    assert!(!get_bool("{}", "b", false));
}

#[test]
fn grafico_deterministic_with_palette() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#facc15"));
}

fn dict_keys(html: &str, lang: &str) -> Vec<String> {
    let start = html.find(&format!("\"{}\":{{", lang)).expect("dict present");
    let rest = &html[start..];
    let end = rest.find("}").unwrap();
    let block = &rest[..end];
    let mut keys = Vec::new();
    let bytes: Vec<char> = block.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut tok = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                tok.push(bytes[j]);
                j += 1;
            }
            if j + 1 < bytes.len() && bytes[j + 1] == ':'
                && !tok.is_empty()
                && tok != lang
                && tok.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                keys.push(tok);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

#[test]
fn page_trilingual_equal_keys() {
    let html = pagina_html();
    for l in ["en", "pt", "es"] {
        assert!(html.contains(&format!("data-lang=\"{}\"", l)));
    }
    assert!(html.contains("localStorage"));
    assert_eq!(dict_keys(html, "pt"), dict_keys(html, "en"));
    assert_eq!(dict_keys(html, "es"), dict_keys(html, "en"));
}

#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).expect(f);
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"));
        assert!(txt.contains("assets/demo.gif"));
    }
}

#[test]
fn routes_health_demo_assess_404() {
    let (s, _, body) = route("GET", "/api/health", "");
    assert_eq!(s, 200);
    assert!(body.contains("\"agente\":\"ara1719\""));
    assert!(body.contains("17190"));
    assert_eq!(route("GET", "/api/demo", "").0, 200);
    assert_eq!(route("POST", "/api/assess", GOOD).0, 200);
    assert_eq!(route("POST", "/api/assess", "{\"painLevel\":99}").0, 400);
    assert_eq!(route("GET", "/nope", "").0, 404);
    assert!(route("GET", "/", "").2.contains("data-lang=\"pt\""));
}
