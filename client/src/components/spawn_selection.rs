#[allow(dead_code)]
#[derive(Default, PartialEq, Clone, Copy)]
pub enum SpawnSelection {
    #[default]
    None, // Nothing selected
    Other, // Anything else
    #[allow(dead_code)]
    MultipleSelections, // Use when multi-selecting
    Starbase, // Only
}
