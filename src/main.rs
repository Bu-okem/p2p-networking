use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    // 1. Setup the Network (3 isolated nodes)
    let mut node_a = Node::new("Node A".to_string());
    let mut node_b = Node::new("Node B".to_string());
    let mut node_c = Node::new("Node C".to_string());

    // 2. THE SPLIT (Both mine Block 1 separately)
    let genesis_hash = node_a.chain.chain.last().unwrap().hash.clone();

    // Node A's version of history
    let mut block_1_a = Block {
        index: 1,
        timestamp: "now".to_string(),
        data: "Alice pays Bob".to_string(), // <--- Conflict!
        previous_hash: genesis_hash.clone(),
        hash: "".to_string(),
        validator: "Node A".to_string(),
    };
    block_1_a.hash = block_1_a.calculate_hash();
    node_a.chain.chain.push(block_1_a);

    // Node B's version of history
    let mut block_1_b = Block {
        index: 1,
        timestamp: "now".to_string(),
        data: "Alice pays Charlie".to_string(), // <--- Conflict!
        previous_hash: genesis_hash.clone(),
        hash: "".to_string(),
        validator: "Node B".to_string(),
    };
    block_1_b.hash = block_1_b.calculate_hash();
    node_b.chain.chain.push(block_1_b);

    // 3. THE RACE (Node A gets ahead)
    let mut block_2_a = Block {
        index: 2,
        timestamp: "now".to_string(),
        data: "Bob pays Dave".to_string(),
        previous_hash: node_a.chain.chain.last().unwrap().hash.clone(),
        hash: "".to_string(),
        validator: "Node A".to_string(),
    };
    block_2_a.hash = block_2_a.calculate_hash();
    node_a.chain.chain.push(block_2_a);

    // 4. THE RESOLUTION
    println!("--- Node C connects to Node B (Short Chain) ---");
    // Node C sees B's chain (Length 2) and accepts it because it's longer than Genesis (Length 1)
    node_c.receive_block(node_b.chain.chain.clone());
    println!(
        "Node C latest block: {}",
        node_c.chain.chain.last().unwrap().data
    );

    println!("\n--- Node C connects to Node A (Long Chain) ---");
    // Node C sees A's chain (Length 3).
    // It should DUMP B's chain and replace it with A's chain.
    node_c.receive_block(node_a.chain.chain.clone());
    println!(
        "Node C latest block: {}",
        node_c.chain.chain.last().unwrap().data
    );
}

#[derive(Clone)]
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
