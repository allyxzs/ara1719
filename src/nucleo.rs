// nucleo.rs — readiness checklist scoring. Pure, deterministic, zero crates.

#[derive(Debug, Clone)]
pub struct Assessment {
    pub score: i64,
    pub band: &'static str,
    pub flags: Vec<&'static str>,
    pub warmup_plan: Vec<&'static str>,
    pub recommendation: &'static str,
}

pub fn get_f64(body: &str, key: &str, default: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        let rest = &body[pos + pat.len()..];
        if let Some(colon) = rest.find(':') {
            let tail = rest[colon + 1..].trim_start();
            let num: String = tail
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.')
                .collect();
            if let Ok(v) = num.parse::<f64>() {
                return v;
            }
        }
    }
    default
}

pub fn get_bool(body: &str, key: &str, default: bool) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        let rest = &body[pos + pat.len()..];
        if let Some(colon) = rest.find(':') {
            let tail = rest[colon + 1..].trim_start();
            if tail.starts_with("true") {
                return true;
            }
            if tail.starts_with("false") {
                return false;
            }
        }
    }
    default
}

pub fn assess(body: &str) -> Result<Assessment, String> {
    let sleep = get_f64(body, "sleepHours", 7.0);
    let pain = get_f64(body, "painLevel", 0.0);
    let load = get_f64(body, "loadIncreasePct", 0.0);
    let rest_days = get_f64(body, "daysSinceRest", 0.0);
    let warmup = get_bool(body, "warmupDone", false);
    let footwear = get_bool(body, "footwearOk", false);
    let surface = get_bool(body, "surfaceOk", false);
    let hydrated = get_bool(body, "hydrated", false);
    if !(0.0..=14.0).contains(&sleep) {
        return Err("sleepHours must be between 0 and 14".into());
    }
    if !(0.0..=10.0).contains(&pain) {
        return Err("painLevel must be between 0 and 10".into());
    }
    if !(-50.0..=100.0).contains(&load) {
        return Err("loadIncreasePct must be between -50 and 100".into());
    }
    if !(0.0..=30.0).contains(&rest_days) {
        return Err("daysSinceRest must be between 0 and 30".into());
    }
    let mut score = 100.0f64;
    let mut flags: Vec<&'static str> = Vec::new();
    if pain > 0.0 {
        score -= (pain * 6.0).min(45.0);
        if pain >= 5.0 {
            flags.push("Pain at 5/10 or more: do not train through it; get it assessed.");
        } else if pain >= 3.0 {
            flags.push("Noticeable pain: keep today easy and watch whether it warms up or worsens.");
        }
    }
    if load > 10.0 {
        score -= ((load - 10.0) * 1.2).min(25.0);
        flags.push("Load jumped more than 10% this week: the classic overuse setup. Trim the plan.");
    }
    if sleep < 7.0 {
        score -= (7.0 - sleep) * 8.0;
        if sleep < 6.0 {
            flags.push("Under 6 hours of sleep: reaction time and tissue tolerance both drop.");
        } else {
            flags.push("Short sleep (under 7 hours): keep the top end of today conservative.");
        }
    }
    if rest_days >= 6.0 {
        score -= 15.0;
        flags.push("Six or more days without rest: schedule a rest day before it schedules you.");
    } else if rest_days >= 4.0 {
        score -= 8.0;
        flags.push("Four or more days since a rest day: plan one this week.");
    }
    if !warmup {
        score -= 12.0;
        flags.push("No warm-up planned: the cheapest injury insurance there is.");
    }
    if !footwear {
        score -= 6.0;
        flags.push("Footwear/gear unchecked: worn shoes and loose kit change how you move.");
    }
    if !surface {
        score -= 6.0;
        flags.push("Surface/route unchecked: camber, holes and traffic deserve a look first.");
    }
    if !hydrated {
        score -= 5.0;
        flags.push("Starting under-fueled or dehydrated: drink and eat something first.");
    }
    let score = score.round().clamp(0.0, 100.0) as i64;
    let (band, warmup_plan, recommendation): (&str, Vec<&str>, &str) = if score >= 80 {
        ("green",
         vec!["5 min easy pulse-raiser", "Dynamic mobility: hips, ankles, thoracic spine",
              "2-3 progressive build-ups toward session pace/effort"],
         "Basics covered. Train as planned and keep the warm-up honest.")
    } else if score >= 55 {
        ("amber",
         vec!["8 min very easy pulse-raiser", "Dynamic mobility plus the stiffest joint twice",
              "Technique drills at low intensity; reassess pain before the main set"],
         "Train, but downgrade: cut intensity or volume by about a third today.")
    } else {
        ("red",
         vec!["10 min gentle walk or easy spin only", "Breathing and light mobility, pain-free range",
              "No main set today; recheck tomorrow"],
         "Rest or gentle movement only today. Protect the streak by protecting the body.")
    };
    if flags.is_empty() {
        flags.push("No warning flags: sleep, load, rest and checklist all look reasonable.");
    }
    Ok(Assessment { score, band, flags, warmup_plan, recommendation })
}

fn json_list(items: &[&str]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format!("\"{}\"", s)).collect();
    format!("[{}]", inner.join(", "))
}

pub fn to_json(a: &Assessment) -> String {
    format!(
        "{{\n  \"agent\": \"ara1719\",\n  \"score\": {},\n  \"band\": \"{}\",\n  \"flags\": {},\n  \"warmupPlan\": {},\n  \"recommendation\": \"{}\",\n  \"disclaimer\": \"Not medical advice. This checklist cannot diagnose, treat or clear you to train.\"\n}}",
        a.score, a.band, json_list(&a.flags), json_list(&a.warmup_plan), a.recommendation
    )
}

pub const DEMO_JSON: &str = "{\"sleepHours\":6.5,\"painLevel\":2,\"loadIncreasePct\":14,\"daysSinceRest\":5,\"warmupDone\":false,\"footwearOk\":true,\"surfaceOk\":true,\"hydrated\":true}";

pub fn demo_result() -> Assessment {
    assess(DEMO_JSON).expect("demo input is valid")
}
