use sha2::{Sha256, Digest};

pub struct MerkleNode {
    pub hash: String,
    pub left: Option<Box<MerkleNode>>,
    pub right: Option<Box<MerkleNode>>,
}

impl MerkleNode {
    pub fn new(data: &str) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        Self {
            hash: format!("{:x}", result),
            left: None,
            right: None,
        }
    }

    pub fn combine(left: MerkleNode, right: MerkleNode) -> Self {
        let combined = format!("{}{}", left.hash, right.hash);
        let mut hasher = Sha256::new();
        hasher.update(combined);
        Self {
            hash: format!("{:x}", hasher.finalize()),
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        }
    }
}
