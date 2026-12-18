//! ARA 1603 pH Scale Notebook core: household substances, classification,
//! universal-indicator colours and [H+] from pH.

pub struct Substance {
    pub name_en: &'static str,
    pub name_pt: &'static str,
    pub name_es: &'static str,
    pub ph: f64,
}

pub const SUBSTANCES: &[Substance] = &[
    Substance { name_en: "stomach acid", name_pt: "ácido do estômago", name_es: "ácido del estómago", ph: 1.5 },
    Substance { name_en: "lemon juice", name_pt: "suco de limão", name_es: "jugo de limón", ph: 2.4 },
    Substance { name_en: "vinegar", name_pt: "vinagre", name_es: "vinagre", ph: 2.9 },
    Substance { name_en: "orange juice", name_pt: "suco de laranja", name_es: "jugo de naranja", ph: 3.5 },
    Substance { name_en: "tomato juice", name_pt: "suco de tomate", name_es: "jugo de tomate", ph: 4.2 },
    Substance { name_en: "black coffee", name_pt: "café preto", name_es: "café negro", ph: 5.0 },
    Substance { name_en: "rainwater (clean)", name_pt: "água da chuva (limpa)", name_es: "agua de lluvia (limpia)", ph: 5.6 },
    Substance { name_en: "milk", name_pt: "leite", name_es: "leche", ph: 6.6 },
    Substance { name_en: "pure water (25 C)", name_pt: "água pura (25 °C)", name_es: "agua pura (25 °C)", ph: 7.0 },
    Substance { name_en: "human blood", name_pt: "sangue humano", name_es: "sangre humana", ph: 7.4 },
    Substance { name_en: "seawater", name_pt: "água do mar", name_es: "agua de mar", ph: 8.1 },
    Substance { name_en: "baking soda solution", name_pt: "solução de bicarbonato", name_es: "solución de bicarbonato", ph: 8.4 },
    Substance { name_en: "soap solution", name_pt: "solução de sabão", name_es: "solución de jabón", ph: 9.5 },
    Substance { name_en: "ammonia cleaner", name_pt: "limpador com amônia", name_es: "limpiador con amoníaco", ph: 11.0 },
    Substance { name_en: "bleach", name_pt: "água sanitária", name_es: "lejía", ph: 12.6 },
    Substance { name_en: "drain cleaner (NaOH)", name_pt: "desentupidor (NaOH)", name_es: "desatascador (NaOH)", ph: 14.0 },
];

pub fn classify(ph: f64) -> &'static str {
    if ph < 6.5 { "acidic" } else if ph > 7.5 { "basic" } else { "near neutral" }
}

/// Approximate universal-indicator colour for a pH value (hex).
pub fn indicator_color(ph: f64) -> String {
    // stops: (pH, r, g, b) red -> orange -> yellow -> green -> blue -> violet
    let stops: [(f64, u8, u8, u8); 8] = [
        (0.0, 220, 38, 38), (2.0, 249, 115, 22), (4.0, 245, 197, 66),
        (6.0, 163, 230, 53), (7.0, 52, 211, 153), (9.0, 34, 211, 238),
        (11.0, 96, 165, 250), (14.0, 167, 139, 250),
    ];
    let ph = ph.clamp(0.0, 14.0);
    for w in stops.windows(2) {
        let (p0, r0, g0, b0) = w[0];
        let (p1, r1, g1, b1) = w[1];
        if ph >= p0 && ph <= p1 {
            let t = (ph - p0) / (p1 - p0);
            let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round() as u8;
            return format!("#{:02x}{:02x}{:02x}", mix(r0, r1), mix(g0, g1), mix(b0, b1));
        }
    }
    "#a78bfa".to_string()
}

pub fn hydrogen_mol_per_l(ph: f64) -> f64 { 10f64.powf(-ph) }

pub fn nearest(ph: f64) -> &'static Substance {
    SUBSTANCES.iter().min_by(|a, b| {
        (a.ph - ph).abs().partial_cmp(&(b.ph - ph).abs()).unwrap()
    }).unwrap()
}

pub struct Report {
    pub ph: f64,
    pub classification: &'static str,
    pub color: String,
    pub h_conc: f64,
    pub nearest_en: &'static str,
    pub nearest_ph: f64,
    pub times_more_acidic_than_neutral: f64,
}

pub fn analyze(ph: f64) -> Result<Report, String> {
    if !(-1.0..=15.0).contains(&ph) {
        return Err("pH outside the notebook range -1..15".to_string());
    }
    let near = nearest(ph);
    Ok(Report {
        ph,
        classification: classify(ph),
        color: indicator_color(ph),
        h_conc: hydrogen_mol_per_l(ph),
        nearest_en: near.name_en,
        nearest_ph: near.ph,
        times_more_acidic_than_neutral: 10f64.powf(7.0 - ph),
    })
}

pub fn report_json(r: &Report) -> String {
    format!(
        "{{\n  \"reference_date\": \"2026-12-18\",\n  \"ph\": {:.2},\n  \"classification\": \"{}\",\n  \"universal_indicator_color\": \"{}\",\n  \"hydrogen_mol_per_l\": {:.3e},\n  \"nearest_household_substance\": \"{}\",\n  \"nearest_ph\": {:.1},\n  \"times_more_acidic_than_neutral\": {:.3e},\n  \"note\": \"Household pH values are typical ranges, not measurements of your sample.\"\n}}",
        r.ph, r.classification, r.color, r.h_conc, r.nearest_en, r.nearest_ph,
        r.times_more_acidic_than_neutral
    )
}

pub fn demo_json() -> String { report_json(&analyze(3.5).unwrap()) }
