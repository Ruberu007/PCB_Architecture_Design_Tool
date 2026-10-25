use pcb_domain::research::{SourceType, TrustTier};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRule {
    pub publisher: String,
    pub manufacturer: Option<String>,
    pub domains: Vec<String>,
    pub tier: TrustTier,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TrustedSourceRegistry {
    pub sources: Vec<SourceRule>,
}
impl Default for TrustedSourceRegistry {
    fn default() -> Self {
        toml::from_str(include_str!("../../../../config/trusted-sources.toml"))
            .expect("validated built-in trust registry")
    }
}
impl TrustedSourceRegistry {
    pub fn from_toml(input: &str) -> Result<Self, &'static str> {
        let result: Self = toml::from_str(input).map_err(|_| "Invalid source registry")?;
        if result.sources.len() > 200
            || result.sources.iter().any(|s| {
                s.domains.is_empty()
                    || s.domains.iter().any(|d| {
                        d.is_empty()
                            || d.contains('/')
                            || d.contains(':')
                            || !d.contains('.')
                            || d != &d.to_ascii_lowercase()
                    })
            })
        {
            return Err("Invalid source registry domain");
        }
        Ok(result)
    }
    pub fn classify(&self, domain: &str) -> (TrustTier, Option<String>, Option<String>) {
        let domain = domain.trim_end_matches('.').to_ascii_lowercase();
        let rule = self
            .sources
            .iter()
            .flat_map(|rule| rule.domains.iter().map(move |d| (d, rule)))
            .filter(|(d, _)| domain == **d || domain.ends_with(&format!(".{d}")))
            .max_by_key(|(d, _)| d.len())
            .map(|(_, r)| r);
        match rule {
            Some(r) => (r.tier, Some(r.publisher.clone()), r.manufacturer.clone()),
            None => (TrustTier::Unknown, None, None),
        }
    }
    pub fn manufacturer_domains(&self) -> Vec<String> {
        self.sources
            .iter()
            .filter(|s| s.tier == TrustTier::Tier1Manufacturer)
            .flat_map(|s| s.domains.clone())
            .collect()
    }
}
pub fn canonicalize(raw: &str) -> Result<Url, &'static str> {
    if raw.len() > 2048 {
        return Err("Source URL is too long");
    }
    let mut url = Url::parse(raw).map_err(|_| "Invalid source URL")?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some_and(|p| p != 443)
    {
        return Err("Sources require HTTPS without credentials or nonstandard ports");
    }
    let host = url
        .host_str()
        .unwrap()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if host == "localhost"
        || !host.contains('.')
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".test")
    {
        return Err("Local and internal source hosts are forbidden");
    }
    if let Ok(ip) = host.trim_matches(['[', ']']).parse::<IpAddr>()
        && !public_ip(ip)
    {
        return Err("Source address is not public");
    }
    url.set_fragment(None);
    let params: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(k, _)| {
            !k.to_ascii_lowercase().starts_with("utm_")
                && !matches!(k.as_ref(), "fbclid" | "gclid" | "mc_cid" | "mc_eid")
        })
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    url.set_query(None);
    if !params.is_empty() {
        url.query_pairs_mut().extend_pairs(params);
    }
    Ok(url)
}
pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let n = u32::from(v);
            ![
                ("0.0.0.0", 8),
                ("10.0.0.0", 8),
                ("100.64.0.0", 10),
                ("127.0.0.0", 8),
                ("169.254.0.0", 16),
                ("172.16.0.0", 12),
                ("192.0.0.0", 24),
                ("192.0.2.0", 24),
                ("192.168.0.0", 16),
                ("198.18.0.0", 15),
                ("198.51.100.0", 24),
                ("203.0.113.0", 24),
                ("224.0.0.0", 3),
            ]
            .iter()
            .any(|(base, bits)| {
                let mask = u32::MAX << (32 - bits);
                n & mask == u32::from(base.parse::<Ipv4Addr>().unwrap()) & mask
            })
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            s[0] & 0xe000 == 0x2000
                && !(s[0] == 0x2001 && (s[1] <= 0x1ff || s[1] == 0xdb8))
                && s[0] != 0x2002
                && !(s[0] == 0x3fff && s[1] < 0x1000)
        }
    }
}
pub fn classify_document(title: &str, url: &str, tier: TrustTier) -> SourceType {
    let s = format!("{title} {url}").to_lowercase();
    if tier == TrustTier::Tier4Community {
        return SourceType::CommunitySource;
    }
    if url.contains("/product/") && !url.to_lowercase().contains(".pdf") {
        SourceType::ProductPage
    } else if s.contains("reference design") || s.contains("reference-design") {
        SourceType::ReferenceDesign
    } else if s.contains("schematic") {
        SourceType::Schematic
    } else if s.contains("hardware") && (s.contains("guide") || s.contains("design")) {
        SourceType::HardwareDesignGuide
    } else if s.contains("application note") || s.contains("app-note") {
        SourceType::ApplicationNote
    } else if s.contains("datasheet") || s.contains("product specification") {
        SourceType::Datasheet
    } else if s.contains("evaluation") || s.contains("development kit") || s.contains("eval board")
    {
        SourceType::EvaluationBoard
    } else if s.contains("user guide") || s.contains("user manual") {
        SourceType::UserGuide
    } else if tier == TrustTier::Tier2AuthorizedDistributor {
        SourceType::DistributorPage
    } else if tier == TrustTier::Tier3AuthoritativeEngineeringSource {
        SourceType::TechnicalNote
    } else {
        SourceType::Other
    }
}
