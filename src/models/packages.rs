use serde::{Deserialize, Serialize};

pub const DEFAULT_PACKAGES_JSON: &str = include_str!("../../app/data/packages.json");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub code: u32,
    pub name: String,
    pub data: String,
    pub validity: String,
    #[serde(default)]
    pub regions: Option<Vec<String>>,
}

pub fn load_default_packages() -> Vec<Package> {
    serde_json::from_str(DEFAULT_PACKAGES_JSON).expect("packages.json padrão deve ser válido")
}

pub fn find_package(packages: &[Package], code: u32) -> Option<Package> {
    packages.iter().find(|p| p.code == code).cloned()
}

/// Remove acentos comuns em português/latim e normaliza para minúsculas.
pub fn normalize_text(value: &str) -> String {
    value
        .trim()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

/// Verifica se o pacote contratado oferece cobertura na região do país consultado.
pub fn package_covers_region(package: Option<&Package>, region: &str) -> bool {
    let Some(pkg) = package else {
        return false;
    };
    if region.trim().is_empty() {
        return false;
    }

    let norm_region = normalize_text(region);
    if let Some(configured_regions) = &pkg.regions {
        let normalized: Vec<String> = configured_regions
            .iter()
            .map(|r| normalize_text(r))
            .collect();
        return normalized.iter().any(|r| r == "global" || r == "*" || r == &norm_region);
    }

    let name = normalize_text(&pkg.name);
    if pkg.code == 301 || name.contains("global") {
        return true;
    }
    if pkg.code == 101 || pkg.code == 102 || name.contains("europa") {
        return norm_region.contains("europa");
    }
    if pkg.code == 201 || pkg.code == 202 || name.contains("america") {
        return norm_region.contains("america");
    }
    false
}
