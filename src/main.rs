use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

#[derive(Debug)]
struct Block {
    index: usize,
    timestamp: u64,
    data: String,
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    fn new(index: usize, data: String, previous_hash: String, difficulty: usize) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let nonce = 0;
        let hash = String::new();
        let mut block = Block {
            index,
            timestamp,
            data,
            previous_hash,
            hash,
            nonce,
        };
        block.mine(difficulty);

        block
    }

    fn calculate_hash(&self) -> String {
        let input = format!(
            "{} {} {} {} {}",
            self.index, self.timestamp, self.data, self.previous_hash, self.nonce
        );

        let result = Sha256::digest(input.as_bytes());
        hex::encode(result)
    }

    fn mine(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);

        loop {
            self.hash = self.calculate_hash();
            if self.hash.starts_with(&target) {
                break;
            }
            self.nonce += 1;
        }
    }
}

struct BlockChain {
    blocks: Vec<Block>,
    difficulty: usize,
}

impl BlockChain {
    fn new(difficulty: usize) -> Self {
        let genenis = Block::new(0, "Genesis".to_string(), "0".to_string(), difficulty);
        let blocks = vec![genenis];
        Self { blocks, difficulty }
    }

    fn add_block(&mut self, data: &str) {
        let previous_block = self.blocks.last().unwrap();
        let new_block = Block::new(
            self.blocks.len(),
            data.to_string(),
            previous_block.hash.clone(),
            self.difficulty,
        );
        self.blocks.push(new_block);
    }

    fn is_valid(&self) -> bool {
        if self.blocks.is_empty() {
            return false;
        }

        let target = "0".repeat(self.difficulty);

        for (i, block) in self.blocks.iter().enumerate() {
            if block.index != i {
                return false;
            }

            if block.hash != block.calculate_hash() {
                return false;
            }

            if !block.hash.starts_with(&target) {
                return false;
            }

            if i == 0 {
                if block.previous_hash != "0" {
                    return false;
                }
            } else if block.previous_hash != self.blocks[i - 1].hash {
                return false;
            }
        }

        true
    }
}

fn main() {
    let mut blockchain = BlockChain::new(3);
    blockchain.add_block("Alice sends Bob 10 coins");
    blockchain.add_block("Bob sends Charlie 5 coins");

    for block in &blockchain.blocks {
        println!("Block:{:?}", block)
    }

    println!("Blockchain validity: {}", blockchain.is_valid());

    println!("Tampering with block...");
    blockchain.blocks[1].data = "Alice sends Bob 1000 coins".to_string();

    println!("Blockchain validity: {}", blockchain.is_valid());
}
