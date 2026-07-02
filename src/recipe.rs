use crate::types::{Ingredient, Machine, MaterialRate, Multipliers, SupplementaryDisplayInfo};

/// Input rates and # machines to get 1/s of output
#[derive(Debug, Clone)]
pub struct NormalizedRecipe {
	pub input_rates: Vec<MaterialRate>,
	pub machine: Machine,
	pub n_machines: f64,
	pub display_info: SupplementaryDisplayInfo,
}

impl NormalizedRecipe {
	pub fn new(
		n_output: u16,
		inputs: &[Ingredient],
		time: f64,
		machine: Machine,
		extra_mults: Multipliers,
	) -> Self {
		let n_output = n_output as f64;
		let mults = extra_mults.clone() * machine.multipliers();

		let n_machines = time / (mults.speed * mults.prod * n_output);

		let input_rates: Vec<_> = inputs
			.iter()
			.map(|i| MaterialRate {
				material: i.material.clone(),
				n_per_sec: i.amount as f64 / (mults.prod * n_output),
			})
			.collect();

		let display_info = SupplementaryDisplayInfo {
			n_equiv: time / n_output,
			extra_mults,
		};

		NormalizedRecipe {
			input_rates,
			machine,
			n_machines,
			display_info,
		}
	}
}
