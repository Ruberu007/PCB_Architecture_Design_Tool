//! Deterministic guard for quantities in untrusted extraction output.
use crate::{DomainError, requirements::*};
use regex::Regex;
use std::sync::LazyLock;
static NUMBERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^a-z0-9_.])([+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+))\s*([a-zµ°%]+)?")
        .unwrap()
});
fn unit(s: &str) -> Option<(&'static str, f64)> {
    Some(match s.to_lowercase().as_str() {
        "mah" => ("capacity", 0.001),
        "ah" => ("capacity", 1.),
        "ua" | "µa" => ("current", 1e-6),
        "ma" => ("current", 0.001),
        "a" => ("current", 1.),
        "mv" => ("voltage", 0.001),
        "v" | "volts" => ("voltage", 1.),
        "hz" => ("frequency", 1.),
        "khz" => ("frequency", 1e3),
        "mhz" => ("frequency", 1e6),
        "mm" => ("length", 0.001),
        "cm" => ("length", 0.01),
        "m" => ("length", 1.),
        "mw" => ("power", 0.001),
        "w" => ("power", 1.),
        "s" | "second" | "seconds" => ("time", 1.),
        "min" | "minute" | "minutes" => ("time", 60.),
        "h" | "hour" | "hours" => ("time", 3600.),
        "ksps" => ("sampling", 1e3),
        "sps" => ("sampling", 1.),
        "°c" | "c" => ("temperature", 1.),
        "%" => ("fraction", 0.01),
        "bit" | "bits" => ("bits", 1.),
        "channel" | "channels" => ("channels", 1.),
        "" => ("count", 1.),
        _ => return None,
    })
}
fn quantities(s: &str) -> Vec<(f64, Option<String>)> {
    NUMBERS
        .captures_iter(s)
        .filter_map(|c| {
            Some((
                c[1].parse().ok()?,
                c.get(2).map(|m| m.as_str().to_lowercase()),
            ))
        })
        .collect()
}
fn numeric_values(c: &RequirementContent) -> Vec<f64> {
    let mut n = match &c.target {
        Some(EngineeringValue::Number(v)) => vec![*v],
        Some(EngineeringValue::Range { minimum, maximum }) => vec![*minimum, *maximum],
        Some(EngineeringValue::Dimensions(v)) => v.clone(),
        _ => vec![],
    };
    n.extend([c.minimum, c.maximum, c.tolerance].into_iter().flatten());
    n
}
fn supports_property(c: &RequirementContent, excerpt: &str) -> bool {
    let title = format!("{} {}", c.title, c.description).to_lowercase();
    let text = excerpt.to_lowercase();
    // Distinguish same-unit properties (width vs height, input vs output, etc.).
    for terms in [
        vec!["width"],
        vec!["height"],
        vec!["thickness"],
        vec!["input"],
        vec!["output"],
        vec!["peak"],
        vec!["sleep"],
        vec!["standby"],
        vec!["idle"],
        vec!["backup"],
        vec!["usb", "vbus"],
        vec!["resolution"],
        vec!["sampling", "sample"],
        vec!["temperature"],
        vec!["runtime", "operate", "operation", "hours", "duration"],
    ] {
        if c.requirement_type == RequirementType::Dimension
            && terms
                .iter()
                .any(|t| ["width", "height", "thickness"].contains(t))
        {
            continue;
        }
        if terms.iter().any(|t| title.contains(t)) && !terms.iter().any(|t| text.contains(t)) {
            return false;
        }
    }
    if title.contains("capacity")
        && !["capacity", "battery", "cell"]
            .iter()
            .any(|word| text.contains(word))
    {
        return false;
    }
    if title.contains("voltage")
        && title.contains("battery")
        && !text.contains("battery")
        && !text.contains("cell")
    {
        return false;
    }
    true
}
pub(crate) fn validate(r: &DraftRequirement) -> Result<(), DomainError> {
    let c = &r.content;
    let mut texts = match &c.target {
        Some(EngineeringValue::Text(s)) => vec![s.as_str()],
        Some(EngineeringValue::List(v)) => v.iter().map(String::as_str).collect(),
        _ => vec![],
    };
    if c.requirement_type == RequirementType::Text {
        texts.push(&c.description);
        texts.push(&c.title);
    }
    let text_quantities = texts
        .iter()
        .flat_map(|s| quantities(s))
        .filter(|(_, u)| {
            u.as_deref().and_then(unit).is_some()
                || c.unit.as_deref().is_some_and(|u| !u.is_empty())
        })
        .collect::<Vec<_>>();
    let values = numeric_values(c);
    if r.origin == RequirementOrigin::AiInferred
        && (!values.is_empty() || !text_quantities.is_empty())
    {
        return Err(DomainError(
            "Unsupported AI-inferred engineering quantity; request explicit engineer input",
        ));
    }
    if r.origin != RequirementOrigin::UserStated {
        return Ok(());
    }
    if values.is_empty() && text_quantities.is_empty() {
        return Ok(());
    }
    if !supports_property(c, &r.source_text) {
        return Err(DomainError(
            "Numeric excerpt does not support this engineering property",
        ));
    }
    let default = unit(c.unit.as_deref().unwrap_or(""));
    let clauses = r.source_text.replace(". ", "\n").replace([';', ','], "\n");
    let source = clauses
        .lines()
        .filter(|clause| supports_property(c, clause))
        .flat_map(quantities)
        .collect::<Vec<_>>();
    let mut used_axes = std::collections::BTreeSet::new();
    let typed = values
        .into_iter()
        .map(|v| (v, c.unit.clone()))
        .chain(text_quantities)
        .collect::<Vec<_>>();
    for (number, u) in typed {
        let target_unit = u.as_deref().and_then(unit).or(default).ok_or(DomainError(
            "Unsupported numeric unit; enter explicitly through engineer review",
        ))?;
        let supported = source.iter().enumerate().position(|(index, (v, u))| {
            if c.requirement_type == RequirementType::Dimension && used_axes.contains(&index) {
                return false;
            }

            let source_unit = match u.as_deref() {
                Some("x" | "to") | None => {
                    if source.iter().any(|(_, u)| {
                        u.as_deref()
                            .and_then(unit)
                            .is_some_and(|x| x.0 == target_unit.0)
                    }) || target_unit.0 == "count"
                    {
                        Some(target_unit)
                    } else {
                        None
                    }
                }
                Some(u) => unit(u),
            };
            source_unit.is_some_and(|x| {
                x.0 == target_unit.0
                    && (v * x.1 - number * target_unit.1).abs()
                        <= 1e-9_f64.max((number * target_unit.1).abs() * 1e-9)
            })
        });
        if let Some(index) = supported {
            used_axes.insert(index);
        } else {
            return Err(DomainError(
                "Numerical requirement is not supported by its exact source excerpt and unit",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn draft(
        title: &str,
        target: serde_json::Value,
        unit: Option<&str>,
        kind: &str,
        origin: &str,
        source: &str,
    ) -> DraftRequirement {
        serde_json::from_value(json!({"content":{"category":"BATTERY","title":title,"description":title,"requirement_type":kind,"target":target,"unit":unit,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"},"origin":origin,"confidence":"LOW","rationale":"Synthetic validation probe","source_text":source,"assumptions":[],"dependencies":[]})).unwrap()
    }
    #[test]
    fn user_stated_numbers_require_property_value_and_equivalent_unit_support() {
        for (title, value, u, source, expected) in [
            (
                "Battery capacity",
                500.,
                "mAh",
                "Battery capacity is 500 mAh",
                true,
            ),
            (
                "Battery capacity",
                500.,
                "mAh",
                "Rechargeable BLE environmental monitor",
                false,
            ),
            (
                "Battery capacity",
                500.,
                "mAh",
                "Battery current is 500 mA",
                false,
            ),
            (
                "Battery capacity",
                0.5,
                "Ah",
                "Battery capacity is 500 mAh",
                true,
            ),
            ("Output voltage", 3.3, "V", "Input voltage is 3.3 V", false),
            (
                "Battery voltage",
                3.3,
                "V",
                "Battery voltage is unknown",
                false,
            ),
            ("PCB height", 25., "mm", "PCB width is 25 mm", false),
            ("Sleep current", 10., "mA", "Peak current is 10 mA", false),
            (
                "Sleep current",
                10.,
                "mA",
                "Peak current is 10 mA. Sleep current is 1 mA",
                false,
            ),
            (
                "Sleep current",
                1.,
                "mA",
                "Peak current is 10 mA. Sleep current is 1 mA",
                true,
            ),
            (
                "Output voltage",
                3.3,
                "V",
                "Output voltage is 3300 mV",
                true,
            ),
        ] {
            assert_eq!(
                validate(&draft(
                    title,
                    json!({"kind":"NUMBER","value":value}),
                    Some(u),
                    "NUMERIC",
                    "USER_STATED",
                    source
                ))
                .is_ok(),
                expected,
                "{title}: {source}"
            );
        }
        assert!(
            validate(&draft(
                "PCB dimensions",
                json!({"kind":"DIMENSIONS","value":[25,20]}),
                Some("mm"),
                "DIMENSION",
                "USER_STATED",
                "PCB dimensions are 25 mm x 20 mm"
            ))
            .is_ok()
        );
        assert!(
            validate(&draft(
                "PCB dimensions",
                json!({"kind":"DIMENSIONS","value":[25,20]}),
                Some("mm"),
                "DIMENSION",
                "USER_STATED",
                "PCB dimensions are not specified"
            ))
            .is_err()
        );
    }
    #[test]
    fn dimension_axes_cannot_reuse_one_source_value() {
        assert!(
            validate(&draft(
                "PCB dimensions",
                json!({"kind":"DIMENSIONS","value":[25,25]}),
                Some("mm"),
                "DIMENSION",
                "USER_STATED",
                "PCB width is 25 mm; height is unspecified"
            ))
            .is_err()
        );
    }
    #[test]
    fn text_quantities_cannot_bypass_provenance_but_identifiers_remain_valid() {
        for text in [
            "500 mAh",
            "3.3 V",
            "10 mA",
            "2 MHz",
            "25 mm",
            "100 kHz",
            "0.5 W",
            "3.0 to 3.3 V",
            "at least 500 mAh",
        ] {
            assert!(
                validate(&draft(
                    "Proposed engineering constraint",
                    json!({"kind":"TEXT","value":text}),
                    None,
                    "TEXT",
                    "AI_INFERRED",
                    ""
                ))
                .is_err(),
                "{text}"
            );
        }
        for text in [
            "ESP32-C6",
            "USB 2.0",
            "I2C",
            "STM32WB55",
            "802.11",
            "TPS62740DSSR",
        ] {
            assert!(
                validate(&draft(
                    "Interface/device identifier",
                    json!({"kind":"TEXT","value":text}),
                    None,
                    "TEXT",
                    "AI_INFERRED",
                    ""
                ))
                .is_ok(),
                "{text}"
            );
        }
    }
}
