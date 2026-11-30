use crate::models::hash_table::{HashTable, HashTableMetrics};
use crate::models::packages::{find_package, load_default_packages, normalize_text, Package};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const DEFAULT_COUNTRIES_JSON: &str = include_str!("../../app/data/countries.json");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CountryRecord {
    pub code: String,
    pub country: String,
    pub region: String,
    pub provider: String,
    pub tech: String,
    pub coordinates: [f64; 2],
}

#[derive(Clone, Debug, Serialize)]
pub struct ItineraryRecommendation {
    pub valid: bool,
    pub error: Option<String>,
    pub requested_codes: Vec<String>,
    pub covered: Vec<CountryRecord>,
    pub uncovered: Vec<String>,
    pub total_hash_comparisons: usize,
    pub recommended_package: Option<Package>,
}

/// Gerencia os países atendidos em memória através da Tabela Hash
/// e sincroniza as alterações em JSON (para localStorage no navegador).
#[derive(Clone, Debug)]
pub struct CountryService {
    pub hash_table: HashTable<CountryRecord>,
    pub packages: Vec<Package>,
}

impl CountryService {
    pub fn new(initial_json: Option<&str>, capacity: usize) -> Result<Self, String> {
        let mut service = Self {
            hash_table: HashTable::new(capacity)?,
            packages: load_default_packages(),
        };
        let raw = initial_json.unwrap_or(DEFAULT_COUNTRIES_JSON);
        if !raw.trim().is_empty() {
            let records: Vec<CountryRecord> =
                serde_json::from_str(raw).map_err(|e| format!("Erro ao ler countries.json: {e}"))?;
            for item in records {
                let code = item.code.trim().to_uppercase();
                if !code.is_empty() && !service.hash_table.contains(&code) {
                    let formatted = Self::validate_and_format(
                        &code,
                        &item.country,
                        &item.region,
                        &item.provider,
                        &item.tech,
                        item.coordinates[0],
                        item.coordinates[1],
                    )?;
                    service.hash_table.put(&code, formatted)?;
                }
            }
        }
        service.hash_table.last_search_comparisons = 0;
        Ok(service)
    }

    pub fn validate_and_format(
        code: &str,
        country: &str,
        region: &str,
        provider: &str,
        tech: &str,
        lat: f64,
        lng: f64,
    ) -> Result<CountryRecord, String> {
        let clean_code = code.trim().to_uppercase();
        if clean_code.len() < 2 || clean_code.len() > 3 {
            return Err("O código do país deve ter 2 ou 3 letras (ex: BR, IT, US).".into());
        }

        let country_name = country.trim().to_string();
        let region_name = region.trim().to_string();
        let provider_name = provider.trim().to_string();
        let tech_name = tech.trim().to_string();

        if country_name.is_empty()
            || region_name.is_empty()
            || provider_name.is_empty()
            || tech_name.is_empty()
        {
            return Err(
                "Todos os campos obrigatórios (país, região, operadora e tecnologia) devem ser preenchidos."
                    .into(),
            );
        }

        Ok(CountryRecord {
            code: clean_code,
            country: country_name,
            region: region_name,
            provider: provider_name,
            tech: tech_name,
            coordinates: [lat, lng],
        })
    }

    pub fn create(
        &mut self,
        code: &str,
        country: &str,
        region: &str,
        provider: &str,
        tech: &str,
        lat: f64,
        lng: f64,
    ) -> Result<CountryRecord, String> {
        let record = Self::validate_and_format(code, country, region, provider, tech, lat, lng)?;
        self.hash_table.put(&record.code, record.clone())?;
        Ok(record)
    }

    pub fn get_by_code(&mut self, code: &str) -> Option<CountryRecord> {
        self.hash_table.search(code)
    }

    pub fn list_all(&self) -> Vec<CountryRecord> {
        let mut items = self.hash_table.values();
        items.sort_by(|a, b| a.country.to_lowercase().cmp(&b.country.to_lowercase()));
        items
    }

    pub fn update(
        &mut self,
        code: &str,
        country: &str,
        region: &str,
        provider: &str,
        tech: &str,
        lat: f64,
        lng: f64,
    ) -> Result<CountryRecord, String> {
        let record = Self::validate_and_format(code, country, region, provider, tech, lat, lng)?;
        self.hash_table.update(&record.code, record.clone())?;
        Ok(record)
    }

    pub fn delete(&mut self, code: &str) -> Result<CountryRecord, String> {
        self.hash_table.remove(code)
    }

    pub fn get_instrumentation(&self) -> HashTableMetrics<CountryRecord> {
        self.hash_table.get_metrics()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.list_all()).unwrap_or_else(|_| "[]".into())
    }

    /// Diferencial da Equipe:
    /// Recebe uma sequência de códigos de países (ex: 'PT, ES, FR'), consulta cada país
    /// na Tabela Hash e recomenda o pacote ideal.
    pub fn recommend_package_for_itinerary(&mut self, codes_raw: &str) -> ItineraryRecommendation {
        let codes: Vec<String> = codes_raw
            .replace(';', ",")
            .split(',')
            .map(|c| c.trim().to_uppercase())
            .filter(|c| !c.is_empty())
            .collect();

        if codes.is_empty() {
            return ItineraryRecommendation {
                valid: false,
                error: Some("Informe ao menos um código de país.".into()),
                requested_codes: Vec::new(),
                covered: Vec::new(),
                uncovered: Vec::new(),
                total_hash_comparisons: 0,
                recommended_package: None,
            };
        }

        let mut covered = Vec::new();
        let mut uncovered = Vec::new();
        let mut total_comparisons = 0;

        for code in &codes {
            let found = self.get_by_code(code);
            total_comparisons += self.hash_table.last_search_comparisons;
            if let Some(country) = found {
                covered.push(country);
            } else {
                uncovered.push(code.clone());
            }
        }

        let regions: BTreeSet<String> = covered
            .iter()
            .map(|item| normalize_text(&item.region))
            .collect();
        let num_stops = covered.len();

        let package_code = if !covered.is_empty() {
            if regions.len() == 1 {
                let reg = regions.iter().next().unwrap();
                if reg.contains("europa") {
                    Some(if num_stops <= 2 { 101 } else { 102 })
                } else if reg.contains("america") {
                    Some(if num_stops <= 2 { 201 } else { 202 })
                } else {
                    Some(301)
                }
            } else {
                Some(301)
            }
        } else {
            None
        };

        let recommended_package = package_code.and_then(|c| find_package(&self.packages, c));

        ItineraryRecommendation {
            valid: true,
            error: None,
            requested_codes: codes,
            covered,
            uncovered,
            total_hash_comparisons: total_comparisons,
            recommended_package,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_country_service_seed_and_itinerary() {
        let mut svc = CountryService::new(None, 11).unwrap();
        assert_eq!(svc.list_all().len(), 8);
        assert!(svc.get_by_code("it").is_some());

        let rec = svc.recommend_package_for_itinerary("PT, ES, FR, IT");
        assert!(rec.valid);
        assert_eq!(rec.covered.len(), 4);
        assert!(rec.uncovered.is_empty());
        assert_eq!(rec.recommended_package.unwrap().code, 102);

        let rec_global = svc.recommend_package_for_itinerary("PT, BR, XX");
        assert_eq!(rec_global.covered.len(), 2);
        assert_eq!(rec_global.uncovered, vec!["XX".to_string()]);
        assert_eq!(rec_global.recommended_package.unwrap().code, 301);
    }
}
