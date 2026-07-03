use crate::recipe::NormalizedRecipe;
use std::ops::{Mul, AddAssign};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct Material(pub String);

impl From<String> for Material {
	fn from(s: String) -> Self {
		Self(s)
	}
}

impl fmt::Display for Material {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0.fmt(f)
	}
}

#[derive(Debug, Clone, derive_more::Mul)]
pub struct MaterialRate {
	pub material: Material,
	pub n_per_sec: f64,
}

impl Mul<f64> for MaterialRate {
	type Output = MaterialRate;

	fn mul(self, multiplier: f64) -> Self::Output {
		let Self { material, n_per_sec } = self;

		let n_per_sec = n_per_sec * multiplier;

		Self { material, n_per_sec }
	}
}

impl AddAssign<f64> for MaterialRate {
	fn add_assign(&mut self, other: f64) {
		self.n_per_sec += other;
	}
}

#[derive(Debug)]
pub struct Ingredient {
	pub material: Material,
	pub amount: u16,
}

#[derive(Debug, Clone, derive_more::Mul)]
#[mul(forward)]
pub struct Multipliers {
	pub speed: f64,
	pub prod: f64,
}

impl Multipliers {
	pub fn new(speed: f64, prod: f64) -> Self {
		Self { speed, prod }
	}
}

#[derive(Debug)]
pub struct Plan {
	pub root: Material,
	pub constraint: MaterialRate,
	pub recipes: HashMap<Material, NormalizedRecipe>
}

#[derive(Debug, Clone, Copy)]
pub enum Machine {
	Asm1,
	Asm2,
	Asm3,
	Chem,
	Foundry,
	Frnc1,
	Frnc2,
	Frnc3,
	Emplant,
	Bio,
	Cryo,
	Centrifuge,
}

impl Machine {
	pub fn multipliers(&self) -> Multipliers {
		match self {
			Machine::Asm1 => Multipliers::new(0.5, 1.0),
			Machine::Asm2 => Multipliers::new(0.75, 1.0),
			Machine::Asm3 => Multipliers::new(1.25, 1.0),
			Machine::Chem => Multipliers::new(1.0, 1.0),
			Machine::Foundry => Multipliers::new(4.0, 1.5),
			Machine::Frnc1 => Multipliers::new(1.0, 1.0),
			Machine::Frnc2 => Multipliers::new(2.0, 1.0),
			Machine::Frnc3 => Multipliers::new(2.0, 1.0),
			Machine::Emplant => Multipliers::new(2.0, 1.5),
			Machine::Bio => Multipliers::new(2.0, 1.5),
			Machine::Cryo => Multipliers::new(2.0, 1.0),
			Machine::Centrifuge => Multipliers::new(1.0, 1.0),
		}
	}
}

#[derive(Debug, Clone)]
pub struct SupplementaryDisplayInfo {
	pub extra_mults: Multipliers,
	pub n_equiv: f64,
}
