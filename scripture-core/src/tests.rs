use super::*;

entities!(
    Naomi, Ruth, Boaz, Bethlehem, Moab, Grain, Cloak, Sheep, Goats, Jesus, Blindness, Fever,
    Healed, Dead, Restored, Follows, Elder, Judge, God, Mercy
);

#[test]
fn moving_keeps_previous_locations_in_the_event_history() {
    let mut world = World::default();
    assert_eq!(world.location(Naomi), None);

    world.move_to(Naomi, Moab);
    world.move_to(Naomi, Bethlehem);

    assert!(world.located(Naomi, Bethlehem));
    assert!(!world.located(Naomi, Moab));
    assert_eq!(
        world.events(),
        &[
            Event::Moved {
                who: Naomi,
                place: Moab
            },
            Event::Moved {
                who: Naomi,
                place: Bethlehem
            }
        ]
    );
}

#[test]
fn handing_on_a_gift_transfers_just_that_item() {
    let mut world = World::default();
    world.give(Boaz, Ruth, Grain);
    world.give(Boaz, Ruth, Cloak);
    world.give(Ruth, Naomi, Grain);

    assert!(world.possesses(Naomi, Grain));
    assert!(!world.possesses(Ruth, Grain));
    assert!(world.possesses(Ruth, Cloak));
    assert!(!world.possesses(Naomi, Cloak));
    assert_eq!(
        world.events().last(),
        Some(&Event::Given {
            giver: Ruth,
            recipient: Naomi,
            item: Grain
        })
    );
}

#[test]
fn replacing_a_count_distinguishes_zero_from_an_unknown_quantity() {
    let mut world = World::default();
    assert_eq!(world.quantity(Boaz, Sheep), None);
    world.count(Boaz, Sheep, 3);
    world.count(Boaz, Goats, 4);
    world.count(Ruth, Sheep, 2);
    world.count(Boaz, Sheep, 0);

    assert_eq!(world.quantity(Boaz, Sheep), Some(0));
    assert_eq!(world.quantity(Boaz, Goats), Some(4));
    assert_eq!(world.quantity(Ruth, Sheep), Some(2));
    assert_eq!(world.quantity(Ruth, Goats), None);
}

#[test]
fn creation_records_the_maker_independently_of_custody() {
    let mut world = World::default();
    world.create(Boaz, Cloak);
    world.give(Boaz, Ruth, Cloak);

    assert_eq!(world.creator(Cloak), Some(Boaz));
    assert!(world.possesses(Ruth, Cloak));
    assert_eq!(
        world.events().first(),
        Some(&Event::Created {
            maker: Boaz,
            thing: Cloak
        })
    );
}

#[test]
fn an_appointment_is_keyed_by_office_and_appointee() {
    let mut world = World::default();
    world.appoint(Boaz, Ruth, Elder);
    world.appoint(God, Ruth, Judge);
    world.appoint(God, Naomi, Elder);

    assert_eq!(world.appointed_by(Ruth, Elder), Some(Boaz));
    assert_eq!(world.appointed_by(Ruth, Judge), Some(God));
    assert_eq!(world.appointed_by(Naomi, Elder), Some(God));
    assert_eq!(world.appointed_by(Naomi, Judge), None);
}

#[test]
fn healing_removes_only_the_patients_named_condition() {
    let mut world = World::default();
    world.mark(Ruth, Blindness);
    world.mark(Ruth, Fever);
    world.mark(Naomi, Blindness);
    world.heal(Jesus, Ruth, Blindness);

    assert!(world.has(Ruth, Healed));
    assert!(!world.has(Ruth, Blindness));
    assert!(world.has(Ruth, Fever));
    assert!(world.has(Naomi, Blindness));
    world.unmark(Ruth, Fever);
    assert!(!world.has(Ruth, Fever));
    assert!(world.has(Ruth, Healed));
}

#[test]
fn restoration_and_death_replace_each_others_status() {
    let mut world = World::default();
    world.die(Ruth);
    world.restore(Ruth);
    assert!(!world.has(Ruth, Dead));
    assert!(world.has(Ruth, Restored));

    world.die(Ruth);
    assert!(world.has(Ruth, Dead));
    assert!(!world.has(Ruth, Restored));
    assert_eq!(
        world.events(),
        &[Event::Died(Ruth), Event::Restored(Ruth), Event::Died(Ruth)]
    );
}

#[test]
fn removing_a_relation_preserves_other_participants_links() {
    let mut world = World::default();
    world.link(Ruth, Follows, Naomi);
    world.link(Ruth, Follows, Boaz);
    world.link(Naomi, Follows, Ruth);
    world.unlink(Ruth, Follows, Naomi);

    assert!(!world.related(Ruth, Follows, Naomi));
    assert!(world.related(Ruth, Follows, Boaz));
    assert!(world.related(Naomi, Follows, Ruth));
    assert_eq!(
        world.events().last(),
        Some(&Event::Unlinked(Ruth, Follows, Naomi))
    );
}

#[test]
fn each_expression_records_its_kind_speaker_and_subject() {
    type Speak = fn(&mut World, Entity, Entity);
    let actions: [(Speak, Expression); 7] = [
        (World::teach, Expression::Teaching),
        (World::promise, Expression::Promise),
        (World::pray, Expression::Prayer),
        (World::vision, Expression::Vision),
        (World::praise, Expression::Praise),
        (World::command, Expression::Command),
        (World::lament, Expression::Lament),
    ];

    for (speak, kind) in actions {
        let mut world = World::default();
        speak(&mut world, Ruth, Mercy);
        for (_, queried_kind) in actions {
            assert_eq!(
                world.expressed(Ruth, queried_kind, Mercy),
                queried_kind == kind
            );
        }
        assert!(!world.expressed(Naomi, kind, Mercy));
        assert!(!world.expressed(Ruth, kind, Grain));
        assert_eq!(
            world.events(),
            &[Event::Expressed {
                speaker: Ruth,
                kind,
                subject: Mercy
            }]
        );
    }
}
