# P2P Blockchain Network Simulation

This project is a simple command-line simulation written in Rust to demonstrate how a decentralized peer-to-peer (P2P) network resolves conflicts in a blockchain. It showcases the fundamental "longest chain wins" rule, which is a core principle for achieving consensus in many blockchain protocols.

## Core Concepts Demonstrated

*   **Blockchain:** A chain of blocks, where each block is cryptographically linked to the previous one using a hash.
*   **Network Split (Fork):** The simulation shows what happens when two nodes on the network create different blocks at the same time, leading to two different versions of the blockchain's history.
*   **Conflict Resolution:** It illustrates how a third node, when presented with two conflicting chains, will always adopt the longer, valid chain, thus resolving the fork and bringing the network back to a consensus.

## How the Simulation Works

The entire simulation runs in the `main` function and follows these steps to demonstrate a classic fork resolution scenario:

1.  **Network Setup:** Three isolated nodes are created: `Node A`, `Node B`, and `Node C`. Each starts with the identical "genesis" block, which is the first block in any blockchain.

2.  **The Split:** A network partition is simulated.
    *   `Node A` creates a new block with the data `"Alice pays Bob"`.
    *   At the same time, `Node B` creates a new block with conflicting data: `"Alice pays Charlie"`.
    *   At this point, Node A and Node B have different, conflicting histories of the same length. This is a "fork".

3.  **The Race:**
    *   `Node A` creates another block (`"Bob pays Dave"`) and adds it to its chain.
    *   Now, `Node A`'s chain has a length of 3 (Genesis -> Block 1a -> Block 2a).
    *   `Node B`'s chain still has a length of 2 (Genesis -> Block 1b).

4.  **The Resolution:** `Node C`, which has only the genesis block, now connects to the network to get the latest state.
    *   First, `Node C` connects to `Node B`. Since Node B's chain (length 2) is longer than Node C's (length 1), Node C adopts Node B's chain.
    *   Next, `Node C` connects to `Node A`. It sees that Node A's chain (length 3) is longer than its current chain (length 2). It discards Node B's chain and adopts Node A's chain as the single source of truth.

This final step successfully demonstrates how the network achieves consensus by following the simple rule of adopting the longest valid chain.

## How to Run

1.  Ensure you have Rust and Cargo installed.
2.  Clone the repository.
3.  Navigate to the project directory and run the simulation:

```sh
cargo run
```

You will see output in the console that prints the state of Node C's blockchain as it connects to the other nodes, showing the conflict resolution in action.