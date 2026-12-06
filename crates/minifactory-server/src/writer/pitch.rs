//! Pitches in the writer (DEC-0072): the requests a pitch answers go to shaping when it is
//! written, a bet is proposed on a shaped pitch only, and accepting the bet is one write:
//! the delivery it creates or extends, the pitch, and the requests, judged before anything
//! is stored so that a bet that cannot be made refuses the acceptance whole.

use minifactory_model::{
    Authorizes, Delivery, DeliveryEvent, DeliveryId, DeliveryStatus, EntityId, Origin, Pitch,
    PitchEvent, PitchId, PitchStatus, Role, Ticket, TicketEvent, TicketStatus, Timestamp,
};
use minifactory_protocol::{Definition, Entity, Event, Recorded, Refusal, Versioned};

use super::{State, judge, now, refused};

/// One record of a bet, judged and not yet written: the record, the entity after it and the
/// sequence it takes.
pub(super) struct Step {
    record: Recorded,
    entity: Entity,
    sequence: u64,
    actor: Role,
}

impl State<'_> {
    fn pitch(&self, id: PitchId) -> Result<(u64, Pitch), Refusal> {
        match self.load(EntityId::Pitch(id))? {
            Some((sequence, Entity::Pitch(pitch))) => Ok((sequence, pitch)),
            Some(_) | None => Err(Refusal::model(format!("{id} does not exist"))),
        }
    }

    fn delivery(&self, id: DeliveryId) -> Result<(u64, Delivery), Refusal> {
        match self.load(EntityId::Delivery(id))? {
            Some((sequence, Entity::Delivery(delivery))) => Ok((sequence, delivery)),
            Some(_) | None => Err(Refusal::model(format!("{id} does not exist"))),
        }
    }

    /// The checks of a definition that name a pitch: the requests it answers exist and wait
    /// in the backlog, and a bet decision names a shaped pitch and, if it extends one, an
    /// active delivery.
    pub(super) fn check_pitch_links(&self, definition: &Definition) -> Result<(), Refusal> {
        match definition {
            Definition::Pitch(pitch) => {
                for (at, id) in pitch.tickets.iter().enumerate() {
                    if pitch.tickets.iter().take(at).any(|seen| seen == id) {
                        return Err(Refusal::model(format!("{id} is named twice")));
                    }
                    match self.load(EntityId::Ticket(*id))? {
                        Some((_, Entity::Ticket(ticket)))
                            if ticket.status == TicketStatus::Backlog => {}
                        Some((_, Entity::Ticket(ticket))) => {
                            return Err(Refusal::model(format!(
                                "{id} is {}: a pitch answers a request that waits in the backlog",
                                ticket.status
                            )));
                        }
                        Some(_) | None => {
                            return Err(Refusal::model(format!("{id} does not exist")));
                        }
                    }
                }
                Ok(())
            }
            Definition::Decision(decision) => {
                let Some(Authorizes::Bet { pitch, into }) = decision.authorizes else {
                    return Ok(());
                };
                if decision.template.as_ref().map(|template| template.kind)
                    != Some(minifactory_model::decision::DecisionKind::Product)
                {
                    return Err(Refusal::model(format!(
                        "{}: a bet is a decision of kind product",
                        decision.id
                    )));
                }
                let (_, found) = self.pitch(pitch)?;
                if found.status != PitchStatus::Shaped {
                    return Err(Refusal::model(format!(
                        "{pitch} is {}: only a shaped pitch is bet on",
                        found.status
                    )));
                }
                if let Some(into) = into {
                    let (_, delivery) = self.delivery(into)?;
                    if delivery.status != DeliveryStatus::Active {
                        return Err(Refusal::model(format!(
                            "{into} is {}: a pitch is added to an active delivery",
                            delivery.status
                        )));
                    }
                }
                Ok(())
            }
            Definition::Mission(_)
            | Definition::Milestone(_)
            | Definition::Fix(_)
            | Definition::Drive(_)
            | Definition::Session(_)
            | Definition::Question(_)
            | Definition::Trap(_)
            | Definition::Delivery(_)
            | Definition::Initiative(_)
            | Definition::Ticket(_)
            | Definition::Product(_)
            | Definition::Research(_)
            | Definition::Bench(_)
            | Definition::Architecture(_) => Ok(()),
        }
    }

    /// Moves the requests a new pitch answers to shaping, in the write that created it.
    pub(super) fn shape_tickets(
        &self,
        pitch: &Pitch,
        sync_id: u64,
        written: &mut Vec<Versioned>,
    ) -> Result<(), Refusal> {
        for id in &pitch.tickets {
            let at = Timestamp::from_unix_seconds(now());
            let steps = self.ticket_step(*id, |_| TicketEvent::Shaping {
                pitch: pitch.id,
                at,
            })?;
            self.put_steps(sync_id, vec![steps], written)?;
        }
        Ok(())
    }

    fn ticket_step(
        &self,
        id: minifactory_model::TicketId,
        event: impl FnOnce(&Ticket) -> TicketEvent,
    ) -> Result<Step, Refusal> {
        let entity_id = EntityId::Ticket(id);
        let Some((sequence, Entity::Ticket(ticket))) = self.load(entity_id)? else {
            return Err(Refusal::model(format!("{id} does not exist")));
        };
        // A pitch moves a request as the policy does: no role is asked to set these.
        let record = Recorded::Event(Event::Ticket(event(&ticket)));
        let entity =
            judge::replay(entity_id, Some(&Entity::Ticket(ticket)), &record).map_err(refused)?;
        Ok(Step {
            record,
            entity,
            sequence: sequence.saturating_add(1),
            actor: Role::Policy,
        })
    }

    /// The requests a dropped pitch answered that are still in shaping, back to the backlog.
    pub(super) fn drop_steps(&self, pitch: &Pitch) -> Result<Vec<Step>, Refusal> {
        let at = Timestamp::from_unix_seconds(now());
        let mut steps = Vec::new();
        for id in &pitch.tickets {
            let in_shaping = matches!(
                self.load(EntityId::Ticket(*id))?,
                Some((_, Entity::Ticket(ticket))) if ticket.status == TicketStatus::Shaping
            );
            if in_shaping {
                steps.push(self.ticket_step(*id, |_| TicketEvent::Unshaped {
                    pitch: pitch.id,
                    at,
                })?);
            }
        }
        Ok(steps)
    }

    pub(super) fn put_steps(
        &self,
        sync_id: u64,
        steps: Vec<Step>,
        written: &mut Vec<Versioned>,
    ) -> Result<(), Refusal> {
        let time = now();
        for step in steps {
            self.put(
                sync_id,
                step.sequence,
                &step.entity,
                &step.record,
                step.actor,
                time,
            )?;
            written.push(Versioned {
                sequence: step.sequence,
                entity: step.entity,
            });
        }
        Ok(())
    }

    /// The records accepting the bet decision `decision` writes besides the decision: the
    /// pitch bet on, the delivery created or extended, and each request moved along.
    pub(super) fn bet_steps(
        &self,
        decision: minifactory_model::DecisionId,
        pitch: PitchId,
        into: Option<DeliveryId>,
        actor: Role,
    ) -> Result<Vec<Step>, Refusal> {
        let (pitch_sequence, found) = self.pitch(pitch)?;
        let mut steps = Vec::new();
        let delivery = if let Some(into) = into {
            let (sequence, delivery) = self.delivery(into)?;
            let record = Recorded::Event(Event::Delivery(DeliveryEvent::PitchAdded {
                delivery: into,
                pitch,
            }));
            let entity = judge::replay(
                EntityId::Delivery(into),
                Some(&Entity::Delivery(delivery)),
                &record,
            )
            .map_err(refused)?;
            steps.push(Step {
                record,
                entity,
                sequence: sequence.saturating_add(1),
                actor,
            });
            into
        } else {
            let number = self.take_number(minifactory_model::EntityKind::Delivery.prefix())?;
            let id = DeliveryId::new(number);
            let delivery = Delivery::new(
                id,
                found.title.clone(),
                found.problem.clone(),
                Origin::Pitch(pitch),
                found.initiative,
            )
            .map_err(|err| Refusal::model(err.to_string()))?;
            let definition = Definition::Delivery(delivery);
            let entity = judge::create(&definition, actor).map_err(refused)?;
            steps.push(Step {
                record: Recorded::Created(definition),
                entity,
                sequence: 1,
                actor,
            });
            id
        };
        let record = Recorded::Event(Event::Pitch(PitchEvent::Bet {
            pitch,
            decision,
            delivery,
        }));
        let entity = judge::replay(
            EntityId::Pitch(pitch),
            Some(&Entity::Pitch(found.clone())),
            &record,
        )
        .map_err(refused)?;
        steps.push(Step {
            record,
            entity,
            sequence: pitch_sequence.saturating_add(1),
            actor,
        });
        let at = Timestamp::from_unix_seconds(now());
        for id in &found.tickets {
            // A request that left shaping on its own (it is done, or won't do) stays as it is.
            let in_shaping = matches!(
                self.load(EntityId::Ticket(*id))?,
                Some((_, Entity::Ticket(ticket))) if ticket.status == TicketStatus::Shaping
            );
            if in_shaping {
                steps.push(self.ticket_step(*id, |_| TicketEvent::Bet {
                    pitch,
                    delivery,
                    at,
                })?);
            }
        }
        Ok(steps)
    }
}
