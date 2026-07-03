mod parse;
mod types;
mod recipe;
mod tree;
mod utils;
mod display;

use tree::Node;
use types::{Plan, MaterialRate};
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
		let unit_constraint = MaterialRate {
			material: plan.root.clone(),
			n_per_sec: 1.0,
		};

		let unit_tree = Node::resolve(unit_constraint, &plan.recipes);

		let mut unit_constrained_source_rate = MaterialRate {
			material: plan.constraint.material,
			n_per_sec: 0.0,
		};
		unit_tree.count_source(&mut unit_constrained_source_rate);

		if unit_constrained_source_rate.n_per_sec == 0.0 {
			anyhow::bail!("constrained source material {} not required",
				unit_constrained_source_rate.material,
			)
		}

		let output_per_sec = plan.constraint.n_per_sec
			/ unit_constrained_source_rate.n_per_sec;

		let output_constraint = MaterialRate {
			material: plan.root,
			n_per_sec: output_per_sec,
		};

		Node::resolve(output_constraint, &plan.recipes)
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
