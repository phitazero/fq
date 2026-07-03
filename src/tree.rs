use crate::types::{Machine, Material, MaterialRate, SupplementaryDisplayInfo};
use crate::recipe::NormalizedRecipe;
use std::collections::HashMap;

#[derive(Debug)]
pub enum Node {
	Source(MaterialRate),
	Produce(ProduceNode),
}

#[derive(Debug)]
pub struct ProduceNode {
	pub output_rate: MaterialRate,
	pub children: Vec<Node>,
	pub machine: Machine,
	pub n_machines: f64,
	pub display_info: SupplementaryDisplayInfo,
}

impl Node {
	pub fn resolve(
		rate: MaterialRate,
		recipes: &HashMap<Material, NormalizedRecipe>
	) -> Self {
		if let Some(recipe) = recipes.get(&rate.material) {
			let NormalizedRecipe {
				input_rates,
				machine,
				n_machines,
				display_info,
			} = (*recipe).clone();

			let n_machines = n_machines * rate.n_per_sec;

			let children: Vec<_> = input_rates
				.into_iter()
				.map(|r| Node::resolve(r * rate.n_per_sec, recipes))
				.collect();

			Self::Produce(ProduceNode {
				output_rate: rate,
				children,
				machine,
				n_machines,
				display_info,
			})
		} else {
			Self::Source(rate)
		}
	}
}
