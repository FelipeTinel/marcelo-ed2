use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HashNode<T> {
    pub key: String,
    pub value: T,
}

#[derive(Clone, Debug, Serialize)]
pub struct BucketMetrics<T> {
    pub index: usize,
    pub count: usize,
    pub has_collision: bool,
    pub keys: Vec<String>,
    pub items: Vec<T>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HashTableMetrics<T> {
    pub capacity: usize,
    pub size: usize,
    pub load_factor: f64,
    pub total_collisions_events: usize,
    pub active_collisions: usize,
    pub used_buckets: usize,
    pub last_search_comparisons: usize,
    pub buckets: Vec<BucketMetrics<T>>,
}

/// Tabela Hash com tratamento de colisões por encadeamento externo (buckets).
/// Inclui instrumentação para observar colisões, fator de carga e comparações.
#[derive(Clone, Debug)]
pub struct HashTable<T: Clone> {
    pub capacity: usize,
    pub buckets: Vec<Vec<HashNode<T>>>,
    pub size: usize,
    pub collisions: usize,
    pub last_search_comparisons: usize,
}

impl<T: Clone> HashTable<T> {
    pub fn new(capacity: usize) -> Result<Self, String> {
        if capacity == 0 {
            return Err("A capacidade da Tabela Hash deve ser maior que zero.".into());
        }
        Ok(Self {
            capacity,
            buckets: vec![Vec::new(); capacity],
            size: 0,
            collisions: 0,
            last_search_comparisons: 0,
        })
    }

    pub fn normalize_key(key: &str) -> Result<String, String> {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            return Err("A chave deve ser uma string não vazia.".into());
        }
        Ok(trimmed.to_uppercase())
    }

    /// Calcula o índice do bucket usando espalhamento polinomial (base 37).
    pub fn hash_function(&self, key: &str) -> Result<usize, String> {
        let normalized = Self::normalize_key(key)?;
        let mut acc: usize = 0;
        for (idx, ch) in normalized.chars().enumerate() {
            let position = idx + 1;
            acc = (acc * 37 + (ch as usize) * position) % self.capacity;
        }
        Ok(acc)
    }

    /// Insere um novo elemento na Tabela Hash. Retorna erro se a chave já existir.
    pub fn put(&mut self, key: &str, value: T) -> Result<(), String> {
        let norm_key = Self::normalize_key(key)?;
        let bucket_idx = self.hash_function(&norm_key)?;
        let bucket = &mut self.buckets[bucket_idx];

        if bucket.iter().any(|node| node.key == norm_key) {
            return Err(format!(
                "O código '{}' já está cadastrado na Tabela Hash.",
                norm_key
            ));
        }

        if !bucket.is_empty() {
            self.collisions += 1;
        }

        bucket.push(HashNode {
            key: norm_key,
            value,
        });
        self.size += 1;
        Ok(())
    }

    /// Busca um elemento pela chave e registra o número de comparações realizadas.
    pub fn search(&mut self, key: &str) -> Option<T> {
        let Ok(norm_key) = Self::normalize_key(key) else {
            self.last_search_comparisons = 0;
            return None;
        };
        let Ok(bucket_idx) = self.hash_function(&norm_key) else {
            self.last_search_comparisons = 0;
            return None;
        };

        let mut comparisons = 0;
        for node in &self.buckets[bucket_idx] {
            comparisons += 1;
            if node.key == norm_key {
                self.last_search_comparisons = comparisons;
                return Some(node.value.clone());
            }
        }

        self.last_search_comparisons = comparisons;
        None
    }

    pub fn contains(&mut self, key: &str) -> bool {
        self.search(key).is_some()
    }

    /// Atualiza o valor associado a uma chave existente.
    pub fn update(&mut self, key: &str, value: T) -> Result<(), String> {
        let norm_key = Self::normalize_key(key)?;
        let bucket_idx = self.hash_function(&norm_key)?;

        for node in &mut self.buckets[bucket_idx] {
            if node.key == norm_key {
                node.value = value;
                return Ok(());
            }
        }

        Err(format!(
            "O código '{}' não foi encontrado para atualização.",
            norm_key
        ))
    }

    /// Remove uma chave da Tabela Hash e retorna seu valor.
    pub fn remove(&mut self, key: &str) -> Result<T, String> {
        let norm_key = Self::normalize_key(key)?;
        let bucket_idx = self.hash_function(&norm_key)?;
        let bucket = &mut self.buckets[bucket_idx];

        if let Some(pos) = bucket.iter().position(|node| node.key == norm_key) {
            let removed = bucket.remove(pos);
            self.size -= 1;
            return Ok(removed.value);
        }

        Err(format!(
            "O código '{}' não foi encontrado para remoção.",
            norm_key
        ))
    }

    /// Retorna todos os valores armazenados percorrendo os buckets.
    pub fn values(&self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.size);
        for bucket in &self.buckets {
            for node in bucket {
                result.push(node.value.clone());
            }
        }
        result
    }

    /// Retorna dados de instrumentação da Tabela Hash para exibição na interface.
    pub fn get_metrics(&self) -> HashTableMetrics<T> {
        let used_buckets = self.buckets.iter().filter(|b| !b.is_empty()).count();
        let active_collisions: usize = self
            .buckets
            .iter()
            .filter(|b| b.len() > 1)
            .map(|b| b.len() - 1)
            .sum();
        let load_factor = ((self.size as f64 / self.capacity as f64) * 100.0).round() / 100.0;

        let buckets = self
            .buckets
            .iter()
            .enumerate()
            .map(|(index, bucket)| BucketMetrics {
                index,
                count: bucket.len(),
                has_collision: bucket.len() > 1,
                keys: bucket.iter().map(|n| n.key.clone()).collect(),
                items: bucket.iter().map(|n| n.value.clone()).collect(),
            })
            .collect();

        HashTableMetrics {
            capacity: self.capacity,
            size: self.size,
            load_factor,
            total_collisions_events: self.collisions,
            active_collisions,
            used_buckets,
            last_search_comparisons: self.last_search_comparisons,
            buckets,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_table_insert_and_search() {
        let mut ht = HashTable::new(5).unwrap();
        ht.put("br", "Brasil".to_string()).unwrap();
        assert_eq!(ht.search("BR"), Some("Brasil".to_string()));
        assert_eq!(ht.size, 1);
        assert_eq!(ht.last_search_comparisons, 1);
    }

    #[test]
    fn test_hash_table_collision_handling() {
        let mut ht = HashTable::new(1).unwrap();
        ht.put("BR", "Brasil".to_string()).unwrap();
        ht.put("PT", "Portugal".to_string()).unwrap();
        ht.put("IT", "Itália".to_string()).unwrap();

        let metrics = ht.get_metrics();
        assert_eq!(metrics.size, 3);
        assert_eq!(metrics.total_collisions_events, 2);
        assert_eq!(metrics.active_collisions, 2);
        assert_eq!(ht.search("IT"), Some("Itália".to_string()));
        assert_eq!(ht.last_search_comparisons, 3);
    }

    #[test]
    fn test_hash_table_update_remove_and_duplicate() {
        let mut ht = HashTable::new(11).unwrap();
        ht.put("BR", "Brasil".to_string()).unwrap();
        assert!(ht.put("br", "Outro".to_string()).is_err());

        ht.update("br", "Brasil 5G".to_string()).unwrap();
        assert_eq!(ht.search("BR"), Some("Brasil 5G".to_string()));

        let removed = ht.remove("BR").unwrap();
        assert_eq!(removed, "Brasil 5G");
        assert_eq!(ht.search("BR"), None);
    }
}
