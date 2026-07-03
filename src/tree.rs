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
				mut display_info,
			} = (*recipe).clone();

			let n_machines = n_machines * rate.n_per_sec;

			let children: Vec<_> = input_rates
				.into_iter()
				.map(|r| Node::resolve(r * rate.n_per_sec, recipes))
				.collect();

			display_info.n_equiv *= rate.n_per_sec;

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

	pub fn count_all_sources(&self, source_rates: &mut Vec<MaterialRate>) {
		match self {
			Node::Source(added_rate) => {
				let rate_opt = source_rates
					.iter_mut()
					.find(|r| r.material == added_rate.material);

				if let Some(rate) = rate_opt {
					*rate += added_rate.n_per_sec;
				} else {
					source_rates.push(added_rate.clone());
				}
			},
			Node::Produce(produce_node) => {
				produce_node.children
					.iter()
					.for_each(|n| n.count_all_sources(source_rates));
			},
		}
	}

	pub fn count_source(&self, source_rate: &mut MaterialRate) {
		match self {
			Node::Source(added_rate) => {
				if source_rate.material == added_rate.material {
					*source_rate += added_rate.n_per_sec;
				}
			},
			Node::Produce(produce_node) => {
				produce_node.children
					.iter()
					.for_each(|n| n.count_source(source_rate));
			},
		}
	}
}
