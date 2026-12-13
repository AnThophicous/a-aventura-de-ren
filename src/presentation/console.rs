use std::time::Duration;

use crate::application::world_opening::{OpenedWorld, WorldOrigin};
use crate::domain::generation::GenerationStage;

pub fn announce(stage: GenerationStage) {
    println!("  {}", describe(stage));
}

pub fn summarize(opened: &OpenedWorld, elapsed: Duration) {
    let map = &opened.map;
    println!();
    println!(
        "{} em {:.2} s.",
        origin_label(opened.origin),
        elapsed.as_secs_f32()
    );
    println!("Semente: {}", map.seed());
    println!(
        "{} lugares e {} tesouros esperando o Ren.",
        map.landmarks().len(),
        map.treasures().len()
    );
    for landmark in map.landmarks() {
        println!(
            "  {:<28} ({:>4}, {:>4})",
            landmark.name, landmark.origin.x, landmark.origin.y
        );
    }
}

pub fn report_failure(message: &str) {
    eprintln!("{message}");
}

fn describe(stage: GenerationStage) -> &'static str {
    match stage {
        GenerationStage::Relief => "Erguendo os morros e as serras…",
        GenerationStage::Waters => "Abrindo os rios, as lagoas e as cachoeiras…",
        GenerationStage::Lands => "Espalhando matas, campos e areia…",
        GenerationStage::Farm => "Arrumando a fazenda dos tios…",
        GenerationStage::Places => "Escolhendo onde ficam a igrejinha e os vizinhos…",
        GenerationStage::Roads => "Abrindo as estradas de terra…",
        GenerationStage::Flora => "Plantando árvores e flores…",
        GenerationStage::Treasures => "Escondendo os tesouros…",
    }
}

fn origin_label(origin: WorldOrigin) -> &'static str {
    match origin {
        WorldOrigin::Loaded => "Mundo aberto do arquivo",
        WorldOrigin::Regenerated => "Mundo refeito a partir da semente do arquivo",
        WorldOrigin::Created => "Mundo novo criado",
    }
}
