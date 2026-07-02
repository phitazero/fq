use crate::types::{Ingredient, Machine, Material, MaterialRate, Multipliers, Plan};
use crate::recipe::NormalizedRecipe;
use anyhow::{anyhow, Context};
use regex::{Match, Regex};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::LazyLock;

// god forgive me
static RECIPE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?P<n_output>\d+)?\s*(?P<output>[A-Za-z_][A-Za-z0-9_]*)\s*<-\s*(?P<inputs>(?:\d+\s*[A-Za-z_][A-Za-z0-9_]*\s*)(?:\+\s*\d+\s*[A-Za-z_][A-Za-z0-9_]*\s*)*)?\s*@\s*(?P<time>(?:[0-9]*\.)?[0-9]+)\s*\[(?P<machine>[A-Za-z_][A-Za-z0-9_]*)\]\s*(?P<speed_mult>(?:[0-9]*\.)?[0-9]+)?(?:\s+(?P<prod_mult>(?:[0-9]*\.)?[0-9]+))?\s*$").unwrap());
static INGREDIENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?P<amount>\d+)\s*(?P<material>[A-Za-z_][A-Za-z0-9_]*)").unwrap());
static MATERIAL_RATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?P<amount>(?:[0-9]*\.)?[0-9]+)\s*(?P<material>[A-Za-z_][A-Za-z0-9_]*)\s*\/\s*(?P<time_unit>s|min)\s*$").unwrap());

impl FromStr for Plan {
	type Err = anyhow::Error;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let mut lines = s
			.lines()
			.filter(|l| !l.trim().is_empty());

		let root: Material = lines
			.next()
			.ok_or(anyhow!("no root"))?
			.trim()
			.to_string()
			.into();

		let constraint: MaterialRate = lines
			.next()
			.ok_or(anyhow!("no constraint"))?
			.parse()
			.context("couldn't parse constraint")?;

		let recipes = lines
			.map(str::parse::<ParsedRecipe>)
			.enumerate()
			.map(|(idx, r)| r.map_err(|e|e.context(format!("in recipe idx {idx}"))))
			.map(|r| r.map(|rec| {
				let ParsedRecipe {
					n_output,
					output,
					inputs,
					machine,
					multipliers,
					time,
				} = rec;

				let normalized = NormalizedRecipe::new(
					n_output,
					&inputs,
					time,
					machine,
					multipliers,
				);

				(output, normalized)
			}))
			.collect::<Result<HashMap<_, _>, _>>()?;

		Ok(Self {
			root,
			constraint,
			recipes,
		})
	}
}

impl FromStr for MaterialRate {
	type Err = anyhow::Error;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let caps = MATERIAL_RATE_RE
			.captures(s)
			.ok_or(anyhow!("invalid syntax"))?;

		let material: Material = caps
			.name("material")
			.unwrap()
			.as_str()
			.to_string()
			.into();

		let n_per_time_unit: f64 = caps
			.name("amount")
			.unwrap()
			.as_str()
			.parse()?;

		let time_unit = caps
			.name("time_unit")
			.unwrap()
			.as_str();

		let n_per_sec = match time_unit {
			"s" => n_per_time_unit,
			"min" => n_per_time_unit / 60.0,
			_ => unreachable!(),
		};

		Ok(Self { material, n_per_sec })
	}
}

impl FromStr for Machine {
	type Err = anyhow::Error;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.to_ascii_lowercase().as_str() {
			"asm1" => Ok(Self::Asm1),
			"asm2" => Ok(Self::Asm2),
			"asm3" => Ok(Self::Asm3),
			"chem" => Ok(Self::Chem),
			"foundry" => Ok(Self::Foundry),
			"frnc1" => Ok(Self::Frnc1),
			"frnc2" => Ok(Self::Frnc2),
			"frnc3" => Ok(Self::Frnc3),
			"emplant" => Ok(Self::Emplant),
			"bio" => Ok(Self::Bio),
			"cryo" => Ok(Self::Cryo),
			"centrifuge" => Ok(Self::Centrifuge),
			other => Err(anyhow!("unknown machine: {other}"))
		}
	}
}

#[derive(Debug)]
pub struct ParsedRecipe {
	pub n_output: u16,
	pub output: Material,
	pub inputs: Vec<Ingredient>,
	pub machine: Machine,
	pub multipliers: Multipliers,
	pub time: f64,
}

impl FromStr for ParsedRecipe {
	type Err = anyhow::Error;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let caps = RECIPE_RE
			.captures(s)
			.ok_or(anyhow!("invalid format"))?;

		let n_output: u16 = caps
			.name("n_output")
			.as_ref()
			.map(Match::as_str)
			.map(str::parse::<u16>)
			.transpose()?
			.unwrap_or(1);

		let output: Material = caps
			.name("output")
			.unwrap()
			.as_str()
			.to_string()
			.into();

		let inputs_str = caps
			.name("inputs")
			.as_ref()
			.map(Match::as_str)
			.unwrap_or("");

		let time: f64 = caps
			.name("time")
			.unwrap()
			.as_str()
			.parse()?;

		let machine: Machine = caps
			.name("machine")
			.unwrap()
			.as_str()
			.parse()?;

		let speed_mult: f64 = caps
			.name("speed_mult")
			.as_ref()
			.map(Match::as_str)
			.map(str::parse)
			.transpose()?
			.unwrap_or(1.0);

		let prod_mult: f64 = caps
			.name("prod_mult")
			.as_ref()
			.map(Match::as_str)
			.map(str::parse)
			.transpose()?
			.unwrap_or(1.0);

		let multipliers = Multipliers::new(speed_mult, prod_mult);

		let inputs = INGREDIENT_RE
			.captures_iter(inputs_str)
			.map(|c| {
				let amount = c
					.name("amount")
					.unwrap()
					.as_str()
					.parse()?;

				let material: Material = c
					.name("material")
					.unwrap()
					.as_str()
					.to_string()
					.into();

				Ok::<Ingredient, anyhow::Error>(Ingredient { material, amount })
			})
			.enumerate()
			.map(|(idx, r)| r.map_err(|e| e.context(format!("in ingredient idx {idx}"))))
			.collect::<Result<Vec<_>, _>>()
			.context("couldn't parse recipe")?;

		Ok(ParsedRecipe {
			n_output,
			output,
			inputs,
			machine,
			multipliers,
			time,
		})
	}
}
