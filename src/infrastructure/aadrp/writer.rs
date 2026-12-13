use std::fmt::Write;

use crate::domain::progress::Progress;

use super::{
    ANIMALS_SECTION, BAG_SECTION, CHANGES_SECTION, DAY_KEY, DRY, EGGS_KEY, EMPTY_PLOT, FACINGS,
    FED, FINDINGS_SECTION, GARDEN_SECTION, HAND_KEY, HOLES_SECTION, MAGIC, MILKED,
    MISSIONS_SECTION, NOTE_MARK, PETTED, REN_KEY, TIME_KEY, VERSION, WATER_KEY, WET,
};

const NOTES: [&str; 2] = [
    "A Aventura de Ren! — o diário do Ren neste mundo.",
    "Apague este arquivo para recomeçar do primeiro dia, no mesmo mundo.",
];

pub fn write_progress(progress: &Progress) -> String {
    let mut text = format!("{MAGIC} {VERSION}\n");
    for note in NOTES {
        let _ = writeln!(text, "{NOTE_MARK} {note}");
    }
    let facing = FACINGS
        .iter()
        .find(|(_, facing)| *facing == progress.facing)
        .map_or("baixo", |(word, _)| word);
    let _ = writeln!(text);
    let _ = writeln!(text, "{DAY_KEY}: {}", progress.day);
    let _ = writeln!(
        text,
        "{TIME_KEY}: {:02}:{:02}",
        progress.minute / 60,
        progress.minute % 60
    );
    let _ = writeln!(
        text,
        "{REN_KEY}: {} {} {facing}",
        progress.feet.x, progress.feet.y
    );
    let _ = writeln!(text, "{WATER_KEY}: {}", progress.water);
    let _ = writeln!(text, "{HAND_KEY}: {}", progress.selected + 1);
    let _ = writeln!(text, "{EGGS_KEY}: {}", progress.eggs);
    let _ = writeln!(text, "\n[{BAG_SECTION}]");
    for (index, stack) in progress.slots.iter().enumerate() {
        if let Some(stack) = stack {
            let _ = writeln!(text, "{} {} {}", index + 1, stack.item.key(), stack.count);
        }
    }
    let _ = writeln!(text, "\n[{CHANGES_SECTION}]");
    for (at, tile) in &progress.alterations {
        let _ = writeln!(text, "{} {} {}", at.x, at.y, tile.kind().symbol as char);
    }
    let _ = writeln!(text, "\n[{GARDEN_SECTION}]");
    for (at, plot) in &progress.plots {
        let (crop, age) = plot
            .plant
            .map_or((EMPTY_PLOT, 0), |plant| (plant.kind.key(), plant.age));
        let wetness = if plot.watered { WET } else { DRY };
        let _ = writeln!(text, "{} {} {crop} {age} {wetness}", at.x, at.y);
    }
    let _ = writeln!(text, "\n[{FINDINGS_SECTION}]");
    for (at, kind) in &progress.findings {
        let _ = writeln!(text, "{} {} {}", at.x, at.y, kind.key());
    }
    let _ = writeln!(text, "\n[{HOLES_SECTION}]");
    for at in &progress.holes {
        let _ = writeln!(text, "{} {}", at.x, at.y);
    }
    let _ = writeln!(text, "\n[{ANIMALS_SECTION}]");
    for (index, care) in progress.cares.iter().enumerate() {
        let marks: Vec<&str> = [
            (care.petted, PETTED),
            (care.fed, FED),
            (care.milked, MILKED),
        ]
        .into_iter()
        .filter(|(given, _)| *given)
        .map(|(_, word)| word)
        .collect();
        if !marks.is_empty() {
            let _ = writeln!(text, "{} {}", index + 1, marks.join(" "));
        }
    }
    let _ = writeln!(text, "\n[{MISSIONS_SECTION}]");
    for (index, done) in progress.tallies.iter().enumerate() {
        let _ = writeln!(text, "{} {done}", index + 1);
    }
    text
}
