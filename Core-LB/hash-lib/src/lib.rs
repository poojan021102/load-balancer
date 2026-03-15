use sha2::{Digest, Sha256};

/// A trait for implementing different hashing strategies
pub trait HashAlgorithm {
    fn hash(&self, key: &str, node: &str) -> u64;
}

/// SHA256-based hash implementation
#[derive(Clone)]
pub struct Sha256Hash;

impl HashAlgorithm for Sha256Hash {
    fn hash(&self, key: &str, node: &str) -> u64 {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hasher.update(node.as_bytes());
        let result = hasher.finalize();
        u64::from_be_bytes(result[0..8].try_into().unwrap())
    }
}

/// Rendezvous hasher for consistent, load-balanced node selection
pub struct RendezvousHasher<H: HashAlgorithm + Clone + Send> {
    hash_algorithm: H,
}

impl<H: HashAlgorithm + Clone + 'static + Send> RendezvousHasher<H> {
    /// Create a new RendezvousHasher with the specified hash algorithm
    pub fn new(hash_algorithm: H) -> Self {
        Self { hash_algorithm }
    }

    /// Sort nodes based on rendezvous hashing algorithm
    /// Returns nodes sorted by their hash value (highest first)
    /// Uses tokio spawn tasks for parallel hash computation
    pub async fn sort_nodes(&self, nodes: Vec<String>, key: String) -> Vec<String> {
        let mut handles = vec![];

        // Spawn parallel tasks for hash computation
        for node in nodes {
            let key_clone = key.clone();
            let hash_algo = self.hash_algorithm.clone();

            let handle = tokio::spawn(async move {
                let hash_value = hash_algo.hash(&key_clone, &node);
                (node, hash_value)
            });

            handles.push(handle);
        }

        // Wait for all tasks to complete and collect results
        let mut weighted_nodes: Vec<(String, u64)> = Vec::new();
        for handle in handles {
            match handle.await {
                Ok(result) => weighted_nodes.push(result),
                Err(_) => continue,
            }
        }

        // Sort by hash value (highest first)
        weighted_nodes.sort_by(|a, b| b.1.cmp(&a.1));
        weighted_nodes.into_iter().map(|(node, _)| node).collect()
    }
}

impl Default for RendezvousHasher<Sha256Hash> {
    fn default() -> Self {
        Self::new(Sha256Hash)
    }
}
