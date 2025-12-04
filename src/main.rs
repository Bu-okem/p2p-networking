use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("GM!");
}

struct Block {
    index: u64,
    timestamp: String,
    data: String,
    previous_hash: String,
    hash: String,
    validator: String,
}

impl Block {
    fn joined_values(&self) -> String {
        format!(
            "{}{}{}{}{}",
            self.index, self.timestamp, self.data, self.validator, self.previous_hash
        )
    }

    fn calculate_hash(&self) -> String {
        let string_data = self.joined_values();
        let mut hasher = Sha256::new();
        hasher.update(string_data.as_bytes());
        let result = hasher.finalize();
        format!("{:x}", result)
    }
}

struct Blockchain {
    chain: Vec<Block>,
}

impl Blockchain {
    fn new() -> Blockchain {
        let mut genesis_block = Block {
            index: 0,
            timestamp: "0".to_string(),
            previous_hash: "0".to_string(),
            hash: "".to_string(),
            data: "genesis".to_string(),
            validator: String::from("genesis"),
        };
        genesis_block.hash = genesis_block.calculate_hash();

        Blockchain {
            chain: vec![genesis_block],
        }
    }

    fn create_pos_block(&mut self, data: String, validators: &Vec<Validator>, random_seed: u64) {
        let winner_address = pick_winner(validators, random_seed);
        let last_block_hash = self.chain.last();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards");

        let mut new_block = Block {
            index: self.chain.len() as u64,
            timestamp: now.as_millis().to_string(),
            previous_hash: match last_block_hash {
                Some(value) => value.hash.to_string(),
                None => "".to_string(),
            },
            data: data,
            validator: winner_address,
            hash: "".to_string(),
        };

        new_block.hash = new_block.calculate_hash();

        self.chain.push(new_block);
    }

    fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.previous_hash != previous.hash || current.calculate_hash() != current.hash {
                return false;
            }
        }
        true
    }
}

struct Node {
    name: String,
    chain: Blockchain,
}

impl Node {
    fn new(name: String) -> Node {
        Node {
            name: name,
            chain: Blockchain::new(),
        }
    }

    fn receive_block(&mut self, new_chain: Vec<Block>) {
        let new_chain = Blockchain { chain: new_chain };
        if new_chain.chain.len() > self.chain.chain.len() && new_chain.is_chain_valid() {
            self.chain.chain = new_chain.chain
        }
    }
}

struct Validator {
    address: String,
    tokens: u64,
}

fn pick_winner(validators: &Vec<Validator>, lucky_number: u64) -> String {
    let mut offset = 0;
    for validator in validators {
        offset += validator.tokens;
        if offset > lucky_number {
            return validator.address.clone();
        }
    }

    return "No winner found".to_string();
}
