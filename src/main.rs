use clap::Parser;
use petgraph::algo::kosaraju_scc;
use petgraph::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
use std::path::{Path, PathBuf};

// Define the CLI arguments structure using Clap
#[derive(Parser, Debug)]
#[clap(author, version, about = "A Rust graph analysis CLI tool")]
struct Args {
    /// Input file containing graph edges (e.g., "userA userB" per line)
    #[clap(short, long, value_parser)]
    input: PathBuf,
}

// Custom error type for better error handling
#[derive(Debug)]
enum CliError {
    Io(io::Error),
    ParseError(String),
}

impl From<io::Error> for CliError {
    fn from(err: io::Error) -> CliError {
        CliError::Io(err)
    }
}

/// The core function to read the file, build the graph, and run the analysis.
fn run_analysis(input_path: &Path) -> Result<(), CliError> {
    // Graph and node storage setup
    let mut graph = DiGraph::<String, String>::new();
    let mut nodes = HashMap::new();

    // 1. Load the graph from the input file
    println!("Loading graph data from: {}", input_path.display());
    load_graph_from_file(input_path, &mut graph, &mut nodes)?;

    // Only proceed if the graph has nodes
    if graph.node_count() == 0 {
        println!("The graph is empty. No analysis performed.");
        return Ok(());
    }

    // 2. Use Kosaraju's algorithm to detect strongly connected components (SCCs)
    let scc = kosaraju_scc(&graph);

    // 3. Print the results
    println!("\n--- Strongly Connected Components (SCC) Analysis ---");
    for (i, component) in scc.iter().enumerate() {
        let usernames: Vec<&String> = component
            .iter()
            .map(|&node_index| &graph[node_index])
            .collect();
        
        println!("Community {} discovered ({} nodes):", i + 1, component.len());
        println!("  Users: {:?}", usernames);
    }
    println!("-----------------------------------------------------\n");

    Ok(())
}

/// Reads edges from a file and populates the petgraph DiGraph.
/// Assumes file format is "userA userB" on each line, separated by whitespace.
fn load_graph_from_file(
    input_path: &Path,
    graph: &mut DiGraph<String, String>,
    nodes: &mut HashMap<String, NodeIndex>,
) -> Result<(), CliError> {
    let file = File::open(input_path)?;
    let reader = BufReader::new(file);

    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        let trimmed_line = line.trim();

        if trimmed_line.is_empty() || trimmed_line.starts_with('#') {
            continue; // Skip empty lines and comments
        }

        let parts: Vec<&str> = trimmed_line.split(',').map(|s| s.trim()).collect();

        if parts.len() != 2 {
            return Err(CliError::ParseError(format!(
                "Line {} does not contain exactly two nodes: '{}'",
                line_num + 1,
                line
            )));
        }

        let user_a = parts[0].to_string();
        let user_b = parts[1].to_string();

        // Add nodes and get their indices, moving ownership of the String into the graph/map
        let user_a_node = *nodes
            .entry(user_a.clone())
            .or_insert_with(|| graph.add_node(user_a));
        let user_b_node = *nodes
            .entry(user_b.clone())
            .or_insert_with(|| graph.add_node(user_b));

        // Add the edge (e.g., "mentions" or "retweets")
        graph.add_edge(user_a_node, user_b_node, "mentions".to_string());
    }

    Ok(())
}

fn main() -> Result<(), CliError> {
    // Parse the CLI arguments
    let args = Args::parse();
    
    // Call the function that performs the core logic
    run_analysis(&args.input)
}