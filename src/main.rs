mod parse;
mod types;
mod recipe;

use types::Source;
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

	let source: Source = content.parse()
		.context("couldn't parse source")?;

	Ok(())
}

fn get_filename() -> anyhow::Result<String> {
	std::env::args()
		.nth(1)
		.ok_or(anyhow!("no filename provided"))
}
