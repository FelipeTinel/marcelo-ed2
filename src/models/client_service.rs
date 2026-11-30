use crate::models::b_tree::{BTree, BTreeMetrics};
use crate::models::client::Client;
use crate::models::country::{CountryRecord, CountryService};
use crate::models::packages::{find_package, load_default_packages, package_covers_region, Package};
use serde::Serialize;

pub const DEFAULT_CLIENTS_JSON: &str = include_str!("../../app/data/clients.json");

#[derive(Clone, Debug, Serialize)]
pub struct DestinationConsultResult {
    pub client: Client,
    pub package: Option<Package>,
    pub country: Option<CountryRecord>,
    pub tree_comparisons: usize,
    pub hash_comparisons: usize,
    pub package_covers_destination: Option<bool>,
    pub client_active: bool,
    pub can_connect: bool,
    pub compatibility_status: String,
    pub compatibility_message: String,
    pub compatibility_reasons: Vec<String>,
}

/// Regras da Etapa 2: clientes indexados exclusivamente pela Árvore B.
/// Os registros completos ficam em `records` (simulação de arquivo JSON com RRN base zero)
/// e a Árvore B armazena apenas (id_cliente -> posição).
#[derive(Clone, Debug)]
pub struct ClientService {
    pub records: Vec<Client>,
    pub packages: Vec<Package>,
    pub tree: BTree<u64, usize>,
}

impl ClientService {
    pub fn new(initial_json: Option<&str>) -> Result<Self, String> {
        let mut service = Self {
            records: Vec::new(),
            packages: load_default_packages(),
            tree: BTree::new(3),
        };

        let raw = initial_json.unwrap_or(DEFAULT_CLIENTS_JSON);
        if !raw.trim().is_empty() {
            let parsed: Vec<Client> =
                serde_json::from_str(raw).map_err(|e| format!("Erro ao ler clients.json: {e}"))?;
            for (position, item) in parsed.into_iter().enumerate() {
                let client = service.validate_client(
                    item.id,
                    &item.name,
                    &item.email,
                    &item.esim,
                    item.pacote,
                    &item.status,
                )?;
                if service.tree.search(&client.id).is_some() {
                    return Err(format!("ID de cliente duplicado no arquivo: {}.", client.id));
                }
                service.records.push(client.clone());
                service.tree.insert(client.id, Some(position));
            }
        }
        service.tree.last_search_comparisons = 0;
        Ok(service)
    }

    pub fn parse_id(value: &str) -> Result<u64, String> {
        let trimmed = value.trim();
        let id = trimmed
            .parse::<u64>()
            .map_err(|_| "O ID do cliente deve ser um inteiro positivo.".to_string())?;
        if id == 0 {
            return Err("O ID do cliente deve ser um inteiro positivo.".into());
        }
        Ok(id)
    }

    pub fn validate_client(
        &self,
        id: u64,
        name: &str,
        email: &str,
        esim: &str,
        pacote: u32,
        status: &str,
    ) -> Result<Client, String> {
        if id == 0 {
            return Err("O ID do cliente deve ser um inteiro positivo.".into());
        }
        let clean_name = name.trim().to_string();
        let clean_email = email.trim().to_string();
        let clean_esim = esim.trim().to_string();
        let clean_status = if status.trim().is_empty() {
            "ativo".to_string()
        } else {
            status.trim().to_lowercase()
        };

        if clean_name.is_empty() || clean_esim.is_empty() {
            return Err("Nome e eSIM são obrigatórios.".into());
        }

        let at_parts: Vec<&str> = clean_email.split('@').collect();
        if at_parts.len() != 2
            || at_parts[0].is_empty()
            || at_parts[1].is_empty()
            || clean_email.chars().any(|c| c.is_whitespace())
        {
            return Err("Informe um e-mail válido.".into());
        }

        if !matches!(clean_status.as_str(), "ativo" | "inativo" | "suspenso") {
            return Err("Status inválido. Use ativo, inativo ou suspenso.".into());
        }

        if find_package(&self.packages, pacote).is_none() {
            return Err("Selecione um pacote válido.".into());
        }

        Ok(Client::new(
            id,
            clean_name,
            clean_email,
            clean_esim,
            pacote,
            clean_status,
        ))
    }

    pub fn get_by_id(&mut self, client_id: u64) -> Option<Client> {
        let position = self.tree.search(&client_id)?;
        self.records.get(position).cloned()
    }

    pub fn list_all(&self) -> Vec<Client> {
        self.tree
            .list_items()
            .into_iter()
            .filter_map(|(_, pos)| pos.and_then(|p| self.records.get(p).cloned()))
            .collect()
    }

    pub fn create(
        &mut self,
        id: u64,
        name: &str,
        email: &str,
        esim: &str,
        pacote: u32,
        status: &str,
    ) -> Result<Client, String> {
        let client = self.validate_client(id, name, email, esim, pacote, status)?;
        if self.tree.search(&client.id).is_some() {
            return Err(format!("Já existe um cliente com ID {}.", client.id));
        }
        let position = self.records.len();
        self.records.push(client.clone());
        self.tree.insert(client.id, Some(position));
        Ok(client)
    }

    pub fn update(
        &mut self,
        client_id: u64,
        name: &str,
        email: &str,
        esim: &str,
        pacote: u32,
        status: &str,
    ) -> Result<Client, String> {
        let Some(position) = self.tree.search(&client_id) else {
            return Err("Cliente não encontrado.".into());
        };
        let client = self.validate_client(client_id, name, email, esim, pacote, status)?;
        if let Some(slot) = self.records.get_mut(position) {
            *slot = client.clone();
        }
        Ok(client)
    }

    pub fn consult_destination(
        &mut self,
        client_id: u64,
        destination: &str,
        countries: &mut CountryService,
    ) -> Result<DestinationConsultResult, String> {
        let client = self
            .get_by_id(client_id)
            .ok_or_else(|| "Cliente não encontrado.".to_string())?;
        let tree_comparisons = self.tree.last_search_comparisons;

        if destination.trim().is_empty() {
            return Err("Informe o código do país de destino.".into());
        }

        let country = countries.get_by_code(destination);
        let hash_comparisons = countries.get_instrumentation().last_search_comparisons;
        let package = find_package(&self.packages, client.pacote);
        let client_active = client.status == "ativo";
        let package_covers = match (&country, &package) {
            (Some(c), Some(p)) => Some(package_covers_region(Some(p), &c.region)),
            _ => None,
        };

        let mut reasons = Vec::new();
        if let Some(c) = &country {
            if !package_covers.unwrap_or(false) {
                let pkg_label = match &package {
                    Some(p) => format!("{} (#{})", p.name, p.code),
                    None => format!("#{}", client.pacote),
                };
                reasons.push(format!(
                    "O pacote {} não cobre {} ({}).",
                    pkg_label, c.country, c.region
                ));
            }
            if client.status == "suspenso" {
                reasons.push("O cliente está com status suspenso e não pode usar a conexão.".into());
            } else if client.status == "inativo" {
                reasons.push(
                    "O cliente está com status inativo; é necessário ativar a linha antes do uso."
                        .into(),
                );
            }
        } else {
            reasons.push(format!(
                "O código {} não possui cobertura na Tabela Hash.",
                destination.trim().to_uppercase()
            ));
        }

        let can_connect = country.is_some() && package_covers.unwrap_or(false) && client_active;
        let (compatibility_status, compatibility_message) = if can_connect {
            let pkg = package.as_ref().unwrap();
            let c = country.as_ref().unwrap();
            (
                "ok".to_string(),
                format!(
                    "Compatível: o pacote {} cobre {} ({}) e o eSIM está ativo.",
                    pkg.name, c.country, c.region
                ),
            )
        } else if country.is_some()
            && package_covers.unwrap_or(false)
            && client.status == "inativo"
        {
            ("warning".to_string(), reasons.join(" "))
        } else {
            ("error".to_string(), reasons.join(" "))
        };

        Ok(DestinationConsultResult {
            client,
            package,
            country,
            tree_comparisons,
            hash_comparisons,
            package_covers_destination: package_covers,
            client_active,
            can_connect,
            compatibility_status,
            compatibility_message,
            compatibility_reasons: reasons,
        })
    }

    pub fn assign_recommended_package(
        &mut self,
        client_id: u64,
        itinerary: &str,
        countries: &mut CountryService,
    ) -> Result<Client, String> {
        let existing = self
            .get_by_id(client_id)
            .ok_or_else(|| "Cliente não encontrado.".to_string())?;
        let rec = countries.recommend_package_for_itinerary(itinerary);
        let Some(pkg) = rec.recommended_package else {
            return Err(
                "O roteiro deve conter apenas destinos com cobertura para associar o pacote."
                    .into(),
            );
        };
        if !rec.valid || !rec.uncovered.is_empty() {
            return Err(
                "O roteiro deve conter apenas destinos com cobertura para associar o pacote."
                    .into(),
            );
        }
        self.update(
            client_id,
            &existing.name,
            &existing.email,
            &existing.esim,
            pkg.code,
            &existing.status,
        )
    }

    pub fn generate_clients(&mut self, count: usize) -> usize {
        let mut generated = 0;
        let mut candidate: u64 = 10001;
        let pkg_count = self.packages.len();
        while generated < count {
            if self.tree.search(&candidate).is_none() {
                let pkg_code = self.packages[generated % pkg_count].code;
                let client = Client::new(
                    candidate,
                    format!("Cliente Demonstração {}", candidate),
                    format!("cliente{}@example.com", candidate),
                    format!("ESIM-{}", candidate),
                    pkg_code,
                    "ativo".to_string(),
                );
                let position = self.records.len();
                self.records.push(client);
                self.tree.insert(candidate, Some(position));
                generated += 1;
            }
            candidate += 1;
        }
        generated
    }

    pub fn get_metrics(&self) -> BTreeMetrics<u64> {
        self.tree.get_metrics()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.records).unwrap_or_else(|_| "[]".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_service_default_clients_seed() {
        let mut svc = ClientService::new(None).unwrap();
        assert_eq!(svc.list_all().len(), 1001);
        let c = svc.get_by_id(10001).unwrap();
        assert!(!c.esim.is_empty());
        assert!(svc.tree.last_search_comparisons > 0);
        assert!(svc.get_metrics().height > 0);
    }

    #[test]
    fn test_client_consult_and_assign_package() {
        let mut clients = ClientService::new(Some("[]")).unwrap();
        let mut countries = CountryService::new(None, 11).unwrap();

        clients
            .create(
                58372,
                "Maria Silva",
                "maria@example.com",
                "ESIM-83921",
                102,
                "ativo",
            )
            .unwrap();

        let res = clients
            .consult_destination(58372, "it", &mut countries)
            .unwrap();
        assert!(res.can_connect);
        assert_eq!(res.compatibility_status, "ok");

        let updated = clients
            .assign_recommended_package(58372, "IT,BR", &mut countries)
            .unwrap();
        assert_eq!(updated.pacote, 301);
    }
}
