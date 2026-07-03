mod parse;
mod types;
mod recipe;
mod tree;
mod utils;
mod display;

use tree::Node;
use types::Plan;
use anyhow::{anyhow, Context};
use std::io::Read;
use std::fs;

fn main() -> anyhow::Result<()> {
	let filename = get_filename()?;

	let mut content = String::new();
	
	fs::File::open(filename)
		.context("couldn't open file")?
		.read_to_string(&mut content)
		.context("couldn't read file")?;

	let plan: Plan = content.parse()
		.context("couldn't parse plan")?;

	let tree = if plan.root != plan.constraint.material {
		unimplemented!("source material constraints")
	} else {
		Node::resolve(plan.constraint, &plan.recipes)
	};

	println!("{tree}");

	let mut sources = Vec::new();
	tree.count_all_sources(&mut sources);

	sources.sort_by_key(|r| r.material.0.to_lowercase());

	println!("==================================================");

	sources
		.iter()
		.for_each(|r| println!("{r}"));

	Ok(())
}

fn get_filename() -> anyhow::Result<String> {
	std::env::args()
		.nth(1)
		.ok_or(anyhow!("no filename provided"))
}
