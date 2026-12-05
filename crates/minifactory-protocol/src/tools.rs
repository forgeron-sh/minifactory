//! The protocol seen as tools (DEC-0105): one per command and per query, named by the tag
//! serde already gives it, so a client that speaks tools, as MCP does, needs no second
//! definition of the messages.

use serde_json::{Map, Value};

use crate::message::{Command, Query};

/// A command or a query, as a tool call names it.
#[derive(Debug, Clone, PartialEq)]
pub enum Call {
    /// Boxed: a command is much larger than a query.
    Command(Box<Command>),
    Query(Query),
}

/// One tool: the name of a command or of a query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    /// Whether the call writes.
    pub writes: bool,
}

/// Every command and query. The two `match`es below have no `_` arm, so a variant added
/// to `Command` or `Query` does not compile until it has its tool here.
pub const TOOLS: [Tool; 13] = [
    Tool {
        name: "create",
        description: "Create one entity: {actor, numbering?, definition}.",
        writes: true,
    },
    Tool {
        name: "append",
        description: "Write one event on one entity read at `sequence`: {actor, id, sequence, event}.",
        writes: true,
    },
    Tool {
        name: "group",
        description: "Write a group of changes on one mission's board, all or none: {actor, mission, changes, read?}.",
        writes: true,
    },
    Tool {
        name: "allocate",
        description: "Hand out the next number of a kind: {kind}.",
        writes: true,
    },
    Tool {
        name: "create_with_drive",
        description: "Create a mission or a session with the drive it owns, both or neither: {actor, definition, drive}.",
        writes: true,
    },
    Tool {
        name: "activate",
        description: "Activate an initiative read at `sequence`, with its drive when it has none: {actor, id, sequence, drive?}.",
        writes: true,
    },
    Tool {
        name: "change_settings",
        description: "Change one setting of the factory, as the human: {actor, setting}.",
        writes: true,
    },
    Tool {
        name: "clean_drive",
        description: "Clean a drive read at `sequence`, once the rules of DEC-0014 allow it: {actor, id, sequence, at}.",
        writes: true,
    },
    Tool {
        name: "entity",
        description: "Read one entity: {id}.",
        writes: false,
    },
    Tool {
        name: "entities",
        description: "Read every entity of a kind: {kind}.",
        writes: false,
    },
    Tool {
        name: "history",
        description: "Read the records of one entity, with who wrote each: {id}.",
        writes: false,
    },
    Tool {
        name: "sync_id",
        description: "Read the project's current syncId: {}.",
        writes: false,
    },
    Tool {
        name: "settings",
        description: "Read the factory's Settings: {}.",
        writes: false,
    },
];

impl Command {
    /// The name of the tool that sends this command.
    pub const fn tool(&self) -> &'static str {
        match self {
            Command::Create(_) => "create",
            Command::Append(_) => "append",
            Command::Group(_) => "group",
            Command::Allocate(_) => "allocate",
            Command::CreateWithDrive(_) => "create_with_drive",
            Command::Activate(_) => "activate",
            Command::ChangeSettings(_) => "change_settings",
            Command::CleanDrive(_) => "clean_drive",
        }
    }
}

impl Query {
    /// The name of the tool that sends this query.
    pub const fn tool(&self) -> &'static str {
        match self {
            Query::Entity { .. } => "entity",
            Query::Entities { .. } => "entities",
            Query::History { .. } => "history",
            Query::SyncId => "sync_id",
            Query::Settings => "settings",
        }
    }
}

impl Call {
    /// Reads the arguments of the tool `name` as the command or query it stands for.
    /// `None` when no tool has that name; the error says what is wrong with the arguments.
    pub fn parse(name: &str, arguments: Option<Value>) -> Option<Result<Call, String>> {
        let tool = TOOLS.iter().find(|tool| tool.name == name)?;
        let mut object = match arguments {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(object)) => object,
            Some(_) => return Some(Err("the arguments must be a JSON object".to_owned())),
        };
        let tag = if tool.writes { "command" } else { "query" };
        object.insert(tag.to_owned(), Value::String(name.to_owned()));
        let value = Value::Object(object);
        Some(if tool.writes {
            serde_json::from_value(value)
                .map(|command| Call::Command(Box::new(command)))
                .map_err(|err| err.to_string())
        } else {
            serde_json::from_value(value)
                .map(Call::Query)
                .map_err(|err| err.to_string())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::Kind;
    use crate::message::Allocate;

    #[test]
    fn a_tool_name_is_the_serde_tag_of_its_message() {
        let command = Command::Allocate(Allocate {
            kind: Kind::Decision,
            ticket_type: None,
        });
        let value = serde_json::to_value(&command).unwrap();
        assert_eq!(value["command"], command.tool());
        let value = serde_json::to_value(Query::SyncId).unwrap();
        assert_eq!(value["query"], Query::SyncId.tool());
    }

    #[test]
    fn arguments_become_the_message_and_unknown_tools_are_none() {
        let call = Call::parse("allocate", Some(serde_json::json!({ "kind": "decision" })));
        assert_eq!(
            call,
            Some(Ok(Call::Command(Box::new(Command::Allocate(Allocate {
                kind: Kind::Decision,
                ticket_type: None,
            })))))
        );
        assert_eq!(
            Call::parse("sync_id", None),
            Some(Ok(Call::Query(Query::SyncId)))
        );
        assert!(matches!(Call::parse("entity", None), Some(Err(_))));
        assert_eq!(Call::parse("nope", None), None);
    }

    #[test]
    fn the_tool_of_a_variant_is_listed_with_the_right_kind_of_call() {
        let id = minifactory_model::EntityId::Decision(minifactory_model::DecisionId::new(1));
        let reads = [
            Query::Entity { id },
            Query::Entities {
                kind: Kind::Decision,
            },
            Query::History { id },
            Query::SyncId,
            Query::Settings,
        ];
        for query in reads {
            let tool = TOOLS.iter().find(|tool| tool.name == query.tool());
            assert_eq!(tool.map(|tool| tool.writes), Some(false), "{query:?}");
        }
        let allocate = Command::Allocate(Allocate {
            kind: Kind::Decision,
            ticket_type: None,
        });
        let tool = TOOLS.iter().find(|tool| tool.name == allocate.tool());
        assert_eq!(tool.map(|tool| tool.writes), Some(true));
        // One tool per variant: 8 commands and 5 queries.
        assert_eq!(TOOLS.iter().filter(|tool| tool.writes).count(), 8);
        assert_eq!(TOOLS.iter().filter(|tool| !tool.writes).count(), 5);
    }

    #[test]
    fn every_tool_has_a_unique_name() {
        for (index, tool) in TOOLS.iter().enumerate() {
            assert!(
                TOOLS[index + 1..]
                    .iter()
                    .all(|other| other.name != tool.name)
            );
        }
    }
}
