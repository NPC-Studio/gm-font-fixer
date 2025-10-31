//! Things to do to update the fom-bof sprite:
//! 1. Import the ttf cleanly into gms2.
//! 2. Make the ascenderoffset 1
//! 3. Run this to add the offset into the font.

use std::fs;

#[derive(Debug, clap::Parser)]
struct Args {
    /// The path to a font file,
    input: camino::Utf8PathBuf,
}

fn main() {
    use clap::Parser;

    let arg = Args::parse();
    let input = arg.input;

    let pifo = include_str!("./../pifo.json");
    let pifo: Vec<PifoOffset> = serde_json::from_str(pifo).unwrap();

    let txt = fs::read_to_string(&input).unwrap();
    let mut value: serde_json::Value =
        serde_json::from_str(&yy_typings::TrailingCommaUtility::clear_trailing_comma_once(&txt))
            .unwrap();
    let value = value.as_object_mut().unwrap();
    let glyphs = value["glyphs"].as_object_mut().unwrap();

    for glyph in glyphs.values_mut() {
        let glyph_data = glyph.as_object_mut().unwrap();
        let character = char::from_u32(glyph_data["character"].as_i64().unwrap() as u32).unwrap();

        if let Some(offset) = pifo
            .iter()
            .find_map(|pifo_offset| (pifo_offset.chr == character).then_some(pifo_offset.off_x))
        {
            glyph_data["offset"] = offset.into();
        }
    }

    println!("{}", serde_json::to_string(&value).unwrap());
}

// "32":{"character":32,"h":13,"offset":0,"shift":3,"w":3,"x":2,"y":2,},

#[derive(Debug, serde::Deserialize)]
struct PifoOffset {
    chr: char,
    off_x: i32,
}
