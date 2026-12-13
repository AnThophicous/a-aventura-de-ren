use crate::domain::geometry::TilePos;
use crate::domain::world::{Landmark, TILE_KINDS, Treasure, WorldMap};

use super::{
    GENERATED_FROM_KEY, HEIGHT_KEY, LEGEND_SECTION, MAGIC, MAP_SECTION, NOTE_MARK, PLACES_SECTION,
    SEED_KEY, TREASURES_SECTION, VERSION, WIDTH_KEY,
};

const NOTES: [&str; 5] = [
    "A Aventura de Ren! — mapa do mundo.",
    "Troque a semente e abra o jogo: o mundo inteiro renasce a partir dela.",
    "Apague este arquivo e o jogo sorteia uma semente nova.",
    "Quem usa a mesma semente ganha o mesmo mundo.",
    "A fazenda dos tios é a única coisa que nunca muda.",
];
const TEXT_OVERHEAD: usize = 64 * 1024;

pub fn write_world(world: &WorldMap) -> String {
    let map_size = ((world.width() + 1) * world.height()) as usize;
    let mut text = String::with_capacity(map_size + TEXT_OVERHEAD);
    write_header(&mut text, world);
    write_legend(&mut text);
    write_places(&mut text, world.landmarks());
    write_treasures(&mut text, world.treasures());
    write_map(&mut text, world);
    text
}

fn write_header(text: &mut String, world: &WorldMap) {
    text.push_str(&format!("{MAGIC} {VERSION}\n"));
    for note in NOTES {
        text.push_str(&format!("{NOTE_MARK} {note}\n"));
    }
    text.push('\n');
    text.push_str(&format!("{SEED_KEY}: {}\n", world.seed()));
    text.push_str(&format!("{GENERATED_FROM_KEY}: {}\n", world.seed()));
    text.push_str(&format!("{WIDTH_KEY}: {}\n", world.width()));
    text.push_str(&format!("{HEIGHT_KEY}: {}\n", world.height()));
}

fn write_legend(text: &mut String) {
    text.push_str(&format!("\n[{LEGEND_SECTION}]\n"));
    for kind in &TILE_KINDS {
        text.push_str(&format!("{} {}\n", kind.symbol as char, kind.name));
    }
}

pub fn write_seed_only(seed: &str) -> String {
    format!("{MAGIC} {VERSION}\n{SEED_KEY}: {seed}\n")
}

fn write_places(text: &mut String, landmarks: &[Landmark]) {
    text.push_str(&format!("\n[{PLACES_SECTION}]\n"));
    for landmark in landmarks {
        let origin = landmark.origin;
        text.push_str(&format!(
            "{} {} {} {}\n",
            landmark.kind.key(),
            origin.x,
            origin.y,
            landmark.name
        ));
    }
}

fn write_treasures(text: &mut String, treasures: &[Treasure]) {
    text.push_str(&format!("\n[{TREASURES_SECTION}]\n"));
    for treasure in treasures {
        text.push_str(&format!(
            "{} {} {}\n",
            treasure.kind.key(),
            treasure.tile.x,
            treasure.tile.y
        ));
    }
}

fn write_map(text: &mut String, world: &WorldMap) {
    text.push_str(&format!("\n[{MAP_SECTION}]\n"));
    for y in 0..world.height() {
        for x in 0..world.width() {
            let symbol = world.tile(TilePos::new(x, y)).kind().symbol;
            text.push(symbol as char);
        }
        text.push('\n');
    }
}
