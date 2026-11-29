//! Executable actions shared by all book modules.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A named participant, place, object, or concept. The same name in two books
/// refers to the same entity, so chapters can build on one another.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity(pub &'static str);

impl fmt::Debug for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[macro_export]
macro_rules! entities {
    ($($name:ident),* $(,)?) => {
        $(
            #[allow(non_upper_case_globals)]
            pub const $name: $crate::Entity = $crate::Entity(stringify!($name));
        )*
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Expression {
    Teaching,
    Promise,
    Prayer,
    Vision,
    Praise,
    Command,
    Lament,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Created {
        maker: Entity,
        thing: Entity,
    },
    Moved {
        who: Entity,
        place: Entity,
    },
    Given {
        giver: Entity,
        recipient: Entity,
        item: Entity,
    },
    Died(Entity),
    Restored(Entity),
    Healed {
        healer: Entity,
        patient: Entity,
        condition: Entity,
    },
    Appointed {
        authority: Entity,
        who: Entity,
        office: Entity,
    },
    Counted {
        who: Entity,
        quantity: Entity,
        value: i64,
    },
    Marked(Entity, Entity),
    Unmarked(Entity, Entity),
    Linked(Entity, Entity, Entity),
    Unlinked(Entity, Entity, Entity),
    Expressed {
        speaker: Entity,
        kind: Expression,
        subject: Entity,
    },
}

/// The current narrative state and an ordered record of its transitions.
/// Facts begin unknown. A chapter can introduce its participants implicitly.
#[derive(Default, Debug)]
pub struct World {
    events: Vec<Event>,
    locations: BTreeMap<Entity, Entity>,
    creators: BTreeMap<Entity, Entity>,
    possessions: BTreeSet<(Entity, Entity)>,
    appointments: BTreeMap<(Entity, Entity), Entity>,
    quantities: BTreeMap<(Entity, Entity), i64>,
    states: BTreeSet<(Entity, Entity)>,
    relations: BTreeSet<(Entity, Entity, Entity)>,
    expressions: BTreeSet<(Entity, Expression, Entity)>,
}

impl World {
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn location(&self, who: Entity) -> Option<Entity> {
        self.locations.get(&who).copied()
    }
    pub fn located(&self, who: Entity, place: Entity) -> bool {
        self.location(who) == Some(place)
    }
    pub fn creator(&self, thing: Entity) -> Option<Entity> {
        self.creators.get(&thing).copied()
    }
    pub fn possesses(&self, who: Entity, item: Entity) -> bool {
        self.possessions.contains(&(who, item))
    }
    pub fn appointed_by(&self, who: Entity, office: Entity) -> Option<Entity> {
        self.appointments.get(&(who, office)).copied()
    }
    pub fn quantity(&self, who: Entity, quantity: Entity) -> Option<i64> {
        self.quantities.get(&(who, quantity)).copied()
    }
    pub fn has(&self, who: Entity, state: Entity) -> bool {
        self.states.contains(&(who, state))
    }
    pub fn related(&self, subject: Entity, relation: Entity, object: Entity) -> bool {
        self.relations.contains(&(subject, relation, object))
    }
    pub fn expressed(&self, speaker: Entity, kind: Expression, subject: Entity) -> bool {
        self.expressions.contains(&(speaker, kind, subject))
    }

    pub fn move_to(&mut self, who: Entity, place: Entity) {
        self.locations.insert(who, place);
        self.events.push(Event::Moved { who, place });
    }
    pub fn create(&mut self, maker: Entity, thing: Entity) {
        self.creators.insert(thing, maker);
        self.events.push(Event::Created { maker, thing });
    }
    pub fn give(&mut self, giver: Entity, recipient: Entity, item: Entity) {
        self.possessions.remove(&(giver, item));
        self.possessions.insert((recipient, item));
        self.events.push(Event::Given {
            giver,
            recipient,
            item,
        });
    }
    pub fn die(&mut self, who: Entity) {
        self.states.remove(&(who, Entity("Restored")));
        self.states.insert((who, Entity("Dead")));
        self.events.push(Event::Died(who));
    }
    pub fn restore(&mut self, who: Entity) {
        self.states.remove(&(who, Entity("Dead")));
        self.states.insert((who, Entity("Restored")));
        self.events.push(Event::Restored(who));
    }
    pub fn heal(&mut self, healer: Entity, patient: Entity, condition: Entity) {
        self.states.remove(&(patient, condition));
        self.states.insert((patient, Entity("Healed")));
        self.events.push(Event::Healed {
            healer,
            patient,
            condition,
        });
    }
    pub fn appoint(&mut self, authority: Entity, who: Entity, office: Entity) {
        self.appointments.insert((who, office), authority);
        self.events.push(Event::Appointed {
            authority,
            who,
            office,
        });
    }
    pub fn count(&mut self, who: Entity, quantity: Entity, value: i64) {
        self.quantities.insert((who, quantity), value);
        self.events.push(Event::Counted {
            who,
            quantity,
            value,
        });
    }
    pub fn mark(&mut self, who: Entity, state: Entity) {
        self.states.insert((who, state));
        self.events.push(Event::Marked(who, state));
    }
    pub fn unmark(&mut self, who: Entity, state: Entity) {
        self.states.remove(&(who, state));
        self.events.push(Event::Unmarked(who, state));
    }
    pub fn link(&mut self, subject: Entity, relation: Entity, object: Entity) {
        self.relations.insert((subject, relation, object));
        self.events.push(Event::Linked(subject, relation, object));
    }
    pub fn unlink(&mut self, subject: Entity, relation: Entity, object: Entity) {
        self.relations.remove(&(subject, relation, object));
        self.events.push(Event::Unlinked(subject, relation, object));
    }
    fn express(&mut self, speaker: Entity, kind: Expression, subject: Entity) {
        self.expressions.insert((speaker, kind, subject));
        self.events.push(Event::Expressed {
            speaker,
            kind,
            subject,
        });
    }
    pub fn teach(&mut self, speaker: Entity, lesson: Entity) {
        self.express(speaker, Expression::Teaching, lesson);
    }
    pub fn promise(&mut self, speaker: Entity, outcome: Entity) {
        self.express(speaker, Expression::Promise, outcome);
    }
    pub fn pray(&mut self, speaker: Entity, request: Entity) {
        self.express(speaker, Expression::Prayer, request);
    }
    pub fn vision(&mut self, seer: Entity, image: Entity) {
        self.express(seer, Expression::Vision, image);
    }
    pub fn praise(&mut self, speaker: Entity, recipient: Entity) {
        self.express(speaker, Expression::Praise, recipient);
    }
    pub fn command(&mut self, speaker: Entity, commandment: Entity) {
        self.express(speaker, Expression::Command, commandment);
    }
    pub fn lament(&mut self, speaker: Entity, loss: Entity) {
        self.express(speaker, Expression::Lament, loss);
    }
}

pub mod prelude {
    pub use crate::{Entity, Event, Expression, World, entities};
}

#[cfg(test)]
mod tests;
