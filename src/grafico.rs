// grafico.rs — deterministic SVG: demo deductions as bars.
use crate::nucleo::demo_result;

pub fn grafico_svg() -> String {
    let demo = demo_result();
    // Demo deductions: pain 12, load jump 5 (4.8 rounded), sleep 4, rest debt 8, no warm-up 12.
    let bars: [(&str, i64); 5] = [
        ("pain", 12), ("load jump", 5), ("sleep", 4), ("rest debt", 8), ("no warm-up", 12),
    ];
    let max = 12i64;
    let (base, top) = (350i64, 70i64);
    let bw = 720 / bars.len() as i64;
    let mut rects = String::new();
    for (i, (label, v)) in bars.iter().enumerate() {
        let h = v * (base - top) / max;
        let x = 90 + i as i64 * bw;
        let opacity = 0.45 + 0.55 * (i as f64 + 1.0) / bars.len() as f64;
        rects += &format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"#facc15\" opacity=\"{:.2}\"/>",
            x, base - h, bw - 18, h, opacity
        );
        rects += &format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#e5edf7\" font-size=\"19\" font-weight=\"700\">-{}</text>",
            x + (bw - 18) / 2, base - h - 10, v
        );
        rects += &format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#a8b8cc\" font-size=\"15\">{}</text>",
            x + (bw - 18) / 2, base + 28, label
        );
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 420\">\
         <rect width=\"880\" height=\"420\" rx=\"24\" fill=\"#0b1220\"/>\
         <text x=\"48\" y=\"46\" fill=\"#e5edf7\" font-size=\"25\" font-weight=\"800\">ARA 1719 · demo score {}/100 ({}) — points deducted</text>\
         <line x1=\"70\" y1=\"{}\" x2=\"830\" y2=\"{}\" stroke=\"#334155\" stroke-width=\"3\"/>{}</svg>\n",
        demo.score, demo.band, base, base, rects
    )
}
