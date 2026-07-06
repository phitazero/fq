use crate::types::{MaterialRate, Machine};
use crate::utils::round_to;
use crate::tree::Node;
use std::fmt::{self, Display, Formatter, Result};
use colored::Colorize;

impl Display for MaterialRate {
	fn fmt(&self, f: &mut Formatter<'_>) -> Result {
		if f.alternate() {
			write!(f, "{} {}/s",
				round_to(self.n_per_sec, 3),
				self.material
			)
		} else {
			write!(f, "{} {}/s",
				round_to(self.n_per_sec, 3),
				self.material
			)
		}
	}
}

impl Display for Machine {
	fn fmt(&self, f: &mut Formatter<'_>) -> Result {
		match self {
			Machine::Asm1 => write!(f, "asm1"),
			Machine::Asm2 => write!(f, "asm2"),
			Machine::Asm3 => write!(f, "asm3"),
			Machine::Chem => write!(f, "chem"),
			Machine::Foundry => write!(f, "foundry"),
			Machine::Frnc1 => write!(f, "frnc1"),
			Machine::Frnc2 => write!(f, "frnc2"),
			Machine::Frnc3 => write!(f, "frnc3"),
			Machine::Emplant => write!(f, "emplant"),
			Machine::Bio => write!(f, "bio"),
			Machine::Cryo => write!(f, "cryo"),
			Machine::Centrifuge => write!(f, "centrifuge"),
		}
	}
}

impl Display for Node {
	fn fmt(&self, f: &mut Formatter<'_>) -> Result {
		print_tree_recursive(self, f, "")
	}
}

fn print_tree_recursive(
	node: &Node,
	f: &mut fmt::Formatter<'_>,
	prefix: &str,
) -> fmt::Result {
	write!(f, "{prefix}")?;
	print_node(f, node)?;

	if let Node::Produce(produce_node) = node {
		for child in &produce_node.children {
			let child_prefix = &format!("    {prefix}");

			print_tree_recursive(child, f, child_prefix)?;
		}
	}

	Ok(())
}

fn print_node(f: &mut Formatter<'_>, node: &Node) -> Result {
	match node {
		Node::Produce(produce_node) => {
			write!(f, "{} : {}",
				format!("{:#}", produce_node.output_rate).truecolor(196, 122, 138).bold(),
				format!("{} {}",
					round_to(produce_node.n_machines, 3),
					produce_node.machine,
				).truecolor(155, 114, 176).bold()
			)?;

			let extra_mults = &produce_node.display_info.extra_mults;

			if extra_mults.prod != 1.0 {
				write!(f, "{}",
					format!(" (+ s: {:.1} p: {:.1})",
						round_to(extra_mults.speed, 2),
						round_to(extra_mults.prod, 2),
					).truecolor(180, 140, 100)
				)?;
			} else if extra_mults.speed != 1.0 {
				write!(f, "{}",
					format!(" (+ s: {:.1})",
						round_to(extra_mults.speed, 2),
					).truecolor(180, 140, 100)
				)?;
			}

			write!(f, " : {}",
				format!("{} equiv",
					round_to(produce_node.display_info.n_equiv, 3),
				).truecolor(148, 118, 140).bold()
			)?;

			write!(f, "\n")
		}

		Node::Source (rate) => {
			write!(f, "{}",
				format!("{rate:#} : [sourced]\n").truecolor(90, 82, 96)
			)
		}
	}
}

pub fn print_sources(sources: &[MaterialRate]) {
	println!("{}",
		"=================================================="
			.to_string()
			.truecolor(143, 102, 117)
			.bold()
	);

	sources
		.iter()
		.for_each(|r| println!("{}", format!("{r}").truecolor(143, 102, 117).bold()));
}
