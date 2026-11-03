use bevy::reflect::Reflect;
use std::fmt::Display;
use strum::VariantArray;

#[derive(VariantArray, Debug, PartialEq, Reflect, Clone, Copy)]
pub enum SelectionIndicator {
    SelectionIndicator,
    SelectionBox,
}

impl Display for SelectionIndicator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SelectionIndicator::SelectionIndicator => {
                write!(
                    formatter,
                    "user_interface/selection/selection_indicator.png"
                )
            }
            SelectionIndicator::SelectionBox => {
                write!(formatter, "user_interface/selection/selection_box.png")
            }
        }
    }
}
