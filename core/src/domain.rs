#![allow(warnings)]

use std::fmt::{self, Debug};

enum Status{
    New,
    InProgress,
    Completed
}

struct Node {
    name: String,
    status: Status,
    content: Option<String>,
    outgoing: Vec<Node>,
}

impl Node {
    fn new(name: String) -> Self {
        Node {
            name,
            status: Status::New,
            content: None,
            outgoing: Vec::new(),
        }
    }

    fn due(&self) -> bool {
        matches!(self.status, Status::New)
    }

    fn add_outgoing(&mut self, node: Node) {
        if let outgoing = &mut self.outgoing {
            outgoing.push(node);
        } else {
            self.outgoing = vec![node];
        }
    }

    /// Removes an outgoing node by its name. If the node is not found, it does nothing.
    fn remove_outgoing(&mut self, node_name: &str) {
        // This could be optimized by using a HashMap or similar data structure for faster lookups, but for simplicity, we'll use retain here.
        self.outgoing.retain(|node| node.name != node_name);
    }
}

struct NodeGraph {
    nodes: Vec<Node>,
}

impl NodeGraph {
    fn new() -> Self {
        NodeGraph {
            nodes: Vec::new(),
        }
    }

    fn add_node(&mut self, node: Node){
        for existing_node in &self.nodes {
            if existing_node.name == node.name {
                dbg!("Node with the same name already exists. Skipping addition.");
                return;
            }
        }
        self.nodes.push(node);
    }
}

impl fmt::Display for NodeGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for node in &self.nodes {
            writeln!(f, " - {}", node.name)?;

        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_node_is_due() {
        let test_node = Node::new("Test Node".to_string());
        assert!(test_node.due());
        assert!(test_node.name == "Test Node");
    }

    #[test]
    fn NodeGraph_display() {
        let graph = NodeGraph::new();
        let display_output = format!("{}", graph);


        assert_eq!(display_output, "sample\n");
        println!("NodeGraph display output: {}", display_output);
    }
}