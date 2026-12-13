//! The complete changing input to the cutaway. Decode one released SOP page.
//! Geometry comes from the room alone. A remembered sighting never places a key sprite.
use serde::Deserialize;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Room {
    Dayroom,
    Kitchen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    Unsearched,
    Found,
    Empty,
    Pocket,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Scene {
    pub room: Room,
    pub board: Option<bool>,
    pub memory: Memory,
    pub walk: bool,
    pub search: bool,
    pub take: bool,
    pub refused: bool,
}

#[derive(Deserialize)]
struct Frame {
    schema: String,
    response: Option<String>,
    view: Released,
}
#[derive(Deserialize)]
struct Released {
    seat: String,
    cognition: Mind,
    actions: Vec<Value>,
}
#[derive(Deserialize)]
struct Mind {
    room: Room,
    board_occupied: Option<bool>,
    pocket: bool,
    last_search: Option<Finding>,
}
#[derive(Deserialize)]
struct Finding {
    spot: String,
    result: String,
}

impl Scene {
    pub fn decode(line: &str) -> Result<Self, &'static str> {
        let frame: Frame = serde_json::from_str(line).map_err(|_| "invalid seat frame")?;
        let v = frame.view;
        if frame.schema != "sop-seat-frame/1" || v.seat != "dennis" {
            return Err("unexpected schema or resident");
        }
        let mind = v.cognition;
        if (mind.room == Room::Kitchen) != mind.board_occupied.is_none() {
            return Err("unexpected board observation");
        }
        let memory = if mind.pocket {
            Memory::Pocket
        } else {
            match mind.last_search {
                None => Memory::Unsearched,
                Some(f) => match (f.spot.as_str(), f.result.as_str()) {
                    ("tin", "found") => Memory::Found,
                    ("tin", "empty") => Memory::Empty,
                    _ => return Err("unsupported cutaway observation"),
                },
            }
        };
        Ok(Self {
            room: mind.room,
            board: mind.board_occupied,
            memory,
            walk: v.actions.iter().any(|a| a == "walk"),
            search: v
                .actions
                .iter()
                .any(|a| a.get("look").and_then(Value::as_str) == Some("tin")),
            take: v.actions.iter().any(|a| a == "take"),
            refused: frame.response.as_deref() == Some("rejected"),
        })
    }

    pub fn observation(&self) -> &'static str {
        if self.refused {
            return "That attempt was refused.";
        }
        match self.memory {
            Memory::Pocket => "The pantry key is in your pocket.",
            Memory::Found => "On your last search, the key was behind the tin.",
            Memory::Empty => "On your last search, there was no key behind the tin.",
            Memory::Unsearched => match self.board {
                Some(true) => "A scrap of paper is pinned to the corkboard.",
                Some(false) => "The corkboard is bare.",
                None => "You have not searched the tin.",
            },
        }
    }
}

pub mod display;
pub mod site;
