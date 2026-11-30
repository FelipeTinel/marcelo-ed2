use serde::Serialize;
use std::fmt::Debug;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BTreeNode<K, V> {
    pub keys: Vec<K>,
    pub values: Vec<Option<V>>,
    pub lower_nodes: Vec<BTreeNode<K, V>>,
    pub full: bool,
}

impl<K, V> BTreeNode<K, V> {
    pub fn new(keys: Vec<K>, values: Vec<Option<V>>) -> Self {
        Self {
            keys,
            values,
            lower_nodes: Vec::new(),
            full: false,
        }
    }

    pub fn is_leaf(&self) -> bool {
        self.lower_nodes.is_empty()
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct BTreeMetrics<K> {
    pub node_size: usize,
    pub min_keys: usize,
    pub total_keys: usize,
    pub height: usize,
    pub total_nodes: usize,
    pub last_search_comparisons: usize,
    pub root_keys: Vec<K>,
    pub root_full: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct BTreeDict<K> {
    pub keys: Vec<K>,
    pub full: bool,
    pub is_leaf: bool,
    pub children: Vec<BTreeDict<K>>,
}

/// Árvore B com ordem parametrizada por `node_size` (capacidade máxima de chaves por nó).
/// Por padrão, `node_size = 3` (similar a uma árvore 2-3-4).
/// Garante balanceamento perfeito onde todas as folhas permanecem no mesmo nível.
#[derive(Clone, Debug)]
pub struct BTree<K: Ord + Clone + Debug, V: Clone + Debug> {
    pub node_size: usize,
    pub min_keys: usize,
    pub root: BTreeNode<K, V>,
    pub last_search_comparisons: usize,
}

impl<K: Ord + Clone + Debug, V: Clone + Debug> BTree<K, V> {
    pub fn new(node_size: usize) -> Self {
        let size = node_size.max(1);
        Self {
            node_size: size,
            min_keys: (size / 2).max(1),
            root: BTreeNode::new(Vec::new(), Vec::new()),
            last_search_comparisons: 0,
        }
    }

    pub fn from_keys(keys: Vec<K>, node_size: usize) -> Self {
        let mut tree = Self::new(node_size);
        for k in keys {
            tree.insert(k, None);
        }
        tree
    }

    fn update_node_full(&self, node: &mut BTreeNode<K, V>) {
        node.full = node.keys.len() >= self.node_size;
    }

    pub fn insert(&mut self, key: K, value: Option<V>) -> bool {
        let (inserted, promoted_key, right_node, promoted_val) =
            Self::insert_recursive(&mut self.root, key, value, self.node_size);

        if let (Some(p_key), Some(mut r_node)) = (promoted_key, right_node) {
            let mut new_root = BTreeNode::new(
                vec![p_key],
                if promoted_val.is_some() {
                    vec![promoted_val]
                } else {
                    vec![None]
                },
            );
            let old_root = std::mem::replace(&mut self.root, BTreeNode::new(Vec::new(), Vec::new()));
            let mut left_node = old_root;
            self.update_node_full(&mut left_node);
            self.update_node_full(&mut r_node);
            new_root.lower_nodes = vec![left_node, r_node];
            self.update_node_full(&mut new_root);
            self.root = new_root;
        }

        inserted
    }

    fn insert_recursive(
        current: &mut BTreeNode<K, V>,
        key: K,
        value: Option<V>,
        node_size: usize,
    ) -> (bool, Option<K>, Option<BTreeNode<K, V>>, Option<V>) {
        if let Some(idx) = current.keys.iter().position(|k| *k == key) {
            if value.is_some() && idx < current.values.len() {
                current.values[idx] = value;
            }
            return (false, None, None, None);
        }

        if current.is_leaf() {
            let insert_idx = current
                .keys
                .iter()
                .position(|k| key < *k)
                .unwrap_or(current.keys.len());

            current.keys.insert(insert_idx, key);
            current.values.insert(insert_idx, value);
            current.full = current.keys.len() >= node_size;

            if current.keys.len() > node_size {
                return Self::split_node(current, node_size);
            }
            return (true, None, None, None);
        }

        let child_idx = current
            .keys
            .iter()
            .position(|k| key < *k)
            .unwrap_or(current.keys.len());

        let (inserted, promoted_key, right_child, promoted_val) =
            Self::insert_recursive(&mut current.lower_nodes[child_idx], key, value, node_size);

        let (Some(p_key), Some(r_child)) = (promoted_key, right_child) else {
            current.full = current.keys.len() >= node_size;
            return (inserted, None, None, None);
        };

        current.keys.insert(child_idx, p_key);
        current.values.insert(child_idx, promoted_val);
        current.lower_nodes.insert(child_idx + 1, r_child);
        current.full = current.keys.len() >= node_size;

        if current.keys.len() > node_size {
            return Self::split_node(current, node_size);
        }

        (true, None, None, None)
    }

    fn split_node(
        node: &mut BTreeNode<K, V>,
        node_size: usize,
    ) -> (bool, Option<K>, Option<BTreeNode<K, V>>, Option<V>) {
        let mid = node.keys.len() / 2;

        let mut right_keys = node.keys.split_off(mid + 1);
        let promoted_key = node.keys.pop().expect("mid key must exist");

        let mut right_values = if node.values.len() > mid + 1 {
            node.values.split_off(mid + 1)
        } else {
            Vec::new()
        };
        let promoted_val = if node.values.len() > mid {
            node.values.pop().flatten()
        } else {
            None
        };

        let mut right_node = BTreeNode::new(
            std::mem::take(&mut right_keys),
            std::mem::take(&mut right_values),
        );

        if !node.is_leaf() {
            let right_children = node.lower_nodes.split_off(mid + 1);
            right_node.lower_nodes = right_children;
        }

        node.full = node.keys.len() >= node_size;
        right_node.full = right_node.keys.len() >= node_size;

        (true, Some(promoted_key), Some(right_node), promoted_val)
    }

    pub fn tree_search_key(&mut self, key: &K) -> bool {
        self.last_search_comparisons = 0;
        Self::search_key_in_node(&self.root, key, &mut self.last_search_comparisons)
    }

    fn search_key_in_node(
        node: &BTreeNode<K, V>,
        key: &K,
        comparisons: &mut usize,
    ) -> bool {
        *comparisons += 1;
        if node.keys.contains(key) {
            return true;
        }
        if node.lower_nodes.is_empty() {
            return false;
        }
        for (i, k) in node.keys.iter().enumerate() {
            *comparisons += 1;
            if key < k {
                return Self::search_key_in_node(&node.lower_nodes[i], key, comparisons);
            }
        }
        Self::search_key_in_node(
            node.lower_nodes.last().expect("non-leaf has children"),
            key,
            comparisons,
        )
    }

    pub fn search(&mut self, key: &K) -> Option<V> {
        self.last_search_comparisons = 0;
        Self::search_in_node(&self.root, key, &mut self.last_search_comparisons)
    }

    fn search_in_node(
        node: &BTreeNode<K, V>,
        key: &K,
        comparisons: &mut usize,
    ) -> Option<V> {
        for (i, k) in node.keys.iter().enumerate() {
            *comparisons += 1;
            if k == key {
                return node.values.get(i).cloned().flatten();
            } else if key < k {
                if i < node.lower_nodes.len() {
                    return Self::search_in_node(&node.lower_nodes[i], key, comparisons);
                }
                return None;
            }
        }
        if node.lower_nodes.len() > node.keys.len() {
            return Self::search_in_node(&node.lower_nodes[node.keys.len()], key, comparisons);
        }
        None
    }

    pub fn delete(&mut self, key: &K) -> bool {
        let deleted = Self::delete_recursive(&mut self.root, key, self.min_keys, self.node_size);
        if deleted && self.root.keys.is_empty() && !self.root.lower_nodes.is_empty() {
            self.root = self.root.lower_nodes.remove(0);
        }
        self.root.full = self.root.keys.len() >= self.node_size;
        deleted
    }

    fn delete_recursive(
        node: &mut BTreeNode<K, V>,
        key: &K,
        min_keys: usize,
        node_size: usize,
    ) -> bool {
        if let Some(idx) = node.keys.iter().position(|k| k == key) {
            if node.is_leaf() {
                node.keys.remove(idx);
                if idx < node.values.len() {
                    node.values.remove(idx);
                }
                node.full = node.keys.len() >= node_size;
                return true;
            }

            // Substitui pelo predecessor (maior chave na subárvore esquerda)
            let (pred_key, pred_val) = Self::extract_predecessor(&mut node.lower_nodes[idx], min_keys, node_size);
            node.keys[idx] = pred_key;
            if idx < node.values.len() {
                node.values[idx] = pred_val;
            }

            if node.lower_nodes[idx].keys.len() < min_keys {
                Self::rebalance_child(node, idx, min_keys, node_size);
            }
            node.full = node.keys.len() >= node_size;
            return true;
        }

        if node.is_leaf() {
            return false;
        }

        let child_idx = node
            .keys
            .iter()
            .position(|k| key < k)
            .unwrap_or(node.keys.len());

        let deleted = Self::delete_recursive(&mut node.lower_nodes[child_idx], key, min_keys, node_size);
        if deleted && node.lower_nodes[child_idx].keys.len() < min_keys {
            Self::rebalance_child(node, child_idx, min_keys, node_size);
        }
        node.full = node.keys.len() >= node_size;
        deleted
    }

    fn extract_predecessor(
        node: &mut BTreeNode<K, V>,
        min_keys: usize,
        node_size: usize,
    ) -> (K, Option<V>) {
        if node.is_leaf() {
            let k = node.keys.pop().expect("leaf has predecessor");
            let v = if node.values.len() > node.keys.len() {
                node.values.pop().flatten()
            } else {
                None
            };
            node.full = node.keys.len() >= node_size;
            return (k, v);
        }

        let last_idx = node.lower_nodes.len() - 1;
        let res = Self::extract_predecessor(&mut node.lower_nodes[last_idx], min_keys, node_size);
        if node.lower_nodes[last_idx].keys.len() < min_keys {
            Self::rebalance_child(node, last_idx, min_keys, node_size);
        }
        node.full = node.keys.len() >= node_size;
        res
    }

    fn rebalance_child(
        parent: &mut BTreeNode<K, V>,
        child_idx: usize,
        min_keys: usize,
        node_size: usize,
    ) {
        // 1. Tenta emprestar do irmão à esquerda
        if child_idx > 0 && parent.lower_nodes[child_idx - 1].keys.len() > min_keys {
            let sep_key = parent.keys[child_idx - 1].clone();
            let sep_val = parent.values.get(child_idx - 1).cloned().flatten();

            let left_sibling = &mut parent.lower_nodes[child_idx - 1];
            let borrowed_key = left_sibling.keys.pop().unwrap();
            let borrowed_val = if left_sibling.values.len() > left_sibling.keys.len() {
                left_sibling.values.pop().flatten()
            } else {
                None
            };
            let borrowed_child = if !left_sibling.lower_nodes.is_empty() {
                Some(left_sibling.lower_nodes.pop().unwrap())
            } else {
                None
            };
            left_sibling.full = left_sibling.keys.len() >= node_size;

            parent.keys[child_idx - 1] = borrowed_key;
            if child_idx - 1 < parent.values.len() {
                parent.values[child_idx - 1] = borrowed_val;
            }

            let child = &mut parent.lower_nodes[child_idx];
            child.keys.insert(0, sep_key);
            child.values.insert(0, sep_val);
            if let Some(bc) = borrowed_child {
                child.lower_nodes.insert(0, bc);
            }
            child.full = child.keys.len() >= node_size;
            parent.full = parent.keys.len() >= node_size;
            return;
        }

        // 2. Tenta emprestar do irmão à direita
        if child_idx + 1 < parent.lower_nodes.len()
            && parent.lower_nodes[child_idx + 1].keys.len() > min_keys
        {
            let sep_key = parent.keys[child_idx].clone();
            let sep_val = parent.values.get(child_idx).cloned().flatten();

            let right_sibling = &mut parent.lower_nodes[child_idx + 1];
            let borrowed_key = right_sibling.keys.remove(0);
            let borrowed_val = if !right_sibling.values.is_empty() {
                right_sibling.values.remove(0)
            } else {
                None
            };
            let borrowed_child = if !right_sibling.lower_nodes.is_empty() {
                Some(right_sibling.lower_nodes.remove(0))
            } else {
                None
            };
            right_sibling.full = right_sibling.keys.len() >= node_size;

            parent.keys[child_idx] = borrowed_key;
            if child_idx < parent.values.len() {
                parent.values[child_idx] = borrowed_val;
            }

            let child = &mut parent.lower_nodes[child_idx];
            child.keys.push(sep_key);
            child.values.push(sep_val);
            if let Some(bc) = borrowed_child {
                child.lower_nodes.push(bc);
            }
            child.full = child.keys.len() >= node_size;
            parent.full = parent.keys.len() >= node_size;
            return;
        }

        // 3. Fusão (Merge)
        if child_idx > 0 {
            let sep_key = parent.keys.remove(child_idx - 1);
            let sep_val = if child_idx - 1 < parent.values.len() {
                parent.values.remove(child_idx - 1)
            } else {
                None
            };
            let mut right = parent.lower_nodes.remove(child_idx);
            let left = &mut parent.lower_nodes[child_idx - 1];
            left.keys.push(sep_key);
            left.values.push(sep_val);
            left.keys.append(&mut right.keys);
            left.values.append(&mut right.values);
            left.lower_nodes.append(&mut right.lower_nodes);
            left.full = left.keys.len() >= node_size;
        } else {
            let sep_key = parent.keys.remove(child_idx);
            let sep_val = if child_idx < parent.values.len() {
                parent.values.remove(child_idx)
            } else {
                None
            };
            let mut right = parent.lower_nodes.remove(child_idx + 1);
            let left = &mut parent.lower_nodes[child_idx];
            left.keys.push(sep_key);
            left.values.push(sep_val);
            left.keys.append(&mut right.keys);
            left.values.append(&mut right.values);
            left.lower_nodes.append(&mut right.lower_nodes);
            left.full = left.keys.len() >= node_size;
        }
        parent.full = parent.keys.len() >= node_size;
    }

    pub fn list_keys(&self) -> Vec<K> {
        if self.root.keys.is_empty() && self.root.lower_nodes.is_empty() {
            return Vec::new();
        }
        let mut result = Vec::new();
        Self::inorder_keys(&self.root, &mut result);
        result
    }

    fn inorder_keys(node: &BTreeNode<K, V>, out: &mut Vec<K>) {
        if node.is_leaf() {
            out.extend(node.keys.iter().cloned());
        } else {
            for i in 0..node.keys.len() {
                if i < node.lower_nodes.len() {
                    Self::inorder_keys(&node.lower_nodes[i], out);
                }
                out.push(node.keys[i].clone());
            }
            if node.lower_nodes.len() > node.keys.len() {
                Self::inorder_keys(&node.lower_nodes[node.keys.len()], out);
            }
        }
    }

    pub fn list_items(&self) -> Vec<(K, Option<V>)> {
        if self.root.keys.is_empty() && self.root.lower_nodes.is_empty() {
            return Vec::new();
        }
        let mut items = Vec::new();
        Self::inorder_items(&self.root, &mut items);
        items
    }

    fn inorder_items(node: &BTreeNode<K, V>, out: &mut Vec<(K, Option<V>)>) {
        if node.is_leaf() {
            for (i, k) in node.keys.iter().enumerate() {
                let v = node.values.get(i).cloned().flatten();
                out.push((k.clone(), v));
            }
        } else {
            for i in 0..node.keys.len() {
                if i < node.lower_nodes.len() {
                    Self::inorder_items(&node.lower_nodes[i], out);
                }
                let v = node.values.get(i).cloned().flatten();
                out.push((node.keys[i].clone(), v));
            }
            if node.lower_nodes.len() > node.keys.len() {
                Self::inorder_items(&node.lower_nodes[node.keys.len()], out);
            }
        }
    }

    pub fn height(&self) -> usize {
        let mut h = 0;
        let mut curr = &self.root;
        while !curr.is_leaf() && !curr.lower_nodes.is_empty() {
            h += 1;
            curr = &curr.lower_nodes[0];
        }
        h
    }

    pub fn count_nodes(&self) -> usize {
        if self.root.keys.is_empty() && self.root.lower_nodes.is_empty() {
            return 0;
        }
        Self::count_nodes_rec(&self.root)
    }

    fn count_nodes_rec(node: &BTreeNode<K, V>) -> usize {
        1 + node
            .lower_nodes
            .iter()
            .map(Self::count_nodes_rec)
            .sum::<usize>()
    }

    pub fn len(&self) -> usize {
        self.list_keys().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get_metrics(&self) -> BTreeMetrics<K> {
        let total_keys = self.len();
        BTreeMetrics {
            node_size: self.node_size,
            min_keys: self.min_keys,
            total_keys,
            height: self.height(),
            total_nodes: self.count_nodes(),
            last_search_comparisons: self.last_search_comparisons,
            root_keys: self.root.keys.clone(),
            root_full: self.root.full,
        }
    }

    pub fn to_dict(&self) -> BTreeDict<K> {
        Self::node_to_dict(&self.root)
    }

    fn node_to_dict(node: &BTreeNode<K, V>) -> BTreeDict<K> {
        BTreeDict {
            keys: node.keys.clone(),
            full: node.full,
            is_leaf: node.is_leaf(),
            children: node.lower_nodes.iter().map(Self::node_to_dict).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_btree_insert_and_root_split() {
        let mut tree: BTree<i32, ()> = BTree::new(3);
        assert!(tree.insert(10, None));
        assert!(tree.insert(20, None));
        assert!(tree.insert(30, None));
        assert_eq!(tree.height(), 0);
        assert!(tree.root.full);

        assert!(tree.insert(25, None));
        assert_eq!(tree.list_keys(), vec![10, 20, 25, 30]);
        assert_eq!(tree.height(), 1);
        assert_eq!(tree.root.keys, vec![25]);
        assert_eq!(tree.root.lower_nodes.len(), 2);
        assert_eq!(tree.root.lower_nodes[0].keys, vec![10, 20]);
        assert_eq!(tree.root.lower_nodes[1].keys, vec![30]);
    }

    #[test]
    fn test_btree_sequential_and_values() {
        let mut tree = BTree::new(3);
        for i in 1..=100 {
            assert!(tree.insert(i, Some(format!("Cliente {}", i))));
        }
        assert_eq!(tree.len(), 100);
        assert!(!tree.insert(50, None));
        assert_eq!(tree.search(&50), Some("Cliente 50".to_string()));
        assert!(tree.last_search_comparisons > 0);
        assert_eq!(tree.search(&999), None);
    }

    #[test]
    fn test_btree_deletion_until_empty() {
        let items = vec![15, 5, 25, 10, 20, 30, 35];
        let mut tree: BTree<i32, ()> = BTree::from_keys(items.clone(), 3);
        for item in &items {
            assert!(tree.delete(item));
            assert!(!tree.tree_search_key(item));
        }
        assert_eq!(tree.len(), 0);
        assert!(tree.list_keys().is_empty());
    }
}
