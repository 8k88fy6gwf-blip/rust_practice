//! Project 30: Archetype Entity Component System (ECS)
//!
//! Implement a pure-safe, type-erased SoA archetype ECS using `TypeId` and
//! generational entity handles. Entities sharing identical component sets
//! live densely together in the same archetype table.

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub id: u32,
    pub gen: u32,
}

#[derive(Default)]
pub struct World {
    generations: Vec<u32>,
    locations: Vec<Option<(usize, usize)>>, // (archetype_idx, row)
    archetypes: Vec<Archetype>,
    archetype_map: HashMap<Vec<TypeId>, usize>,
}

struct Archetype {
    types: Vec<TypeId>,
    entities: Vec<Entity>,
    columns: Vec<Vec<Box<dyn Any>>>,
}

impl World {
    pub fn new() -> Self {
        todo!()
    }

    pub fn spawn_one<T: 'static>(&mut self, component: T) -> Entity {
        todo!()
    }

    pub fn spawn_pair<A: 'static, B: 'static>(&mut self, a: A, b: B) -> Entity {
        todo!()
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        todo!()
    }

    pub fn get<T: 'static>(&self, entity: Entity) -> Option<&T> {
        todo!()
    }

    pub fn get_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        todo!()
    }

    pub fn query_one<T: 'static>(&self) -> Vec<(Entity, &T)> {
        todo!()
    }

    /// Iterate all archetypes containing both `A` and `B` (where `A != B`),
    /// passing `(&mut A, &B)` for each matching entity.
    pub fn query_pair_mut<A: 'static, B: 'static>(&mut self, f: impl FnMut(Entity, &mut A, &B)) {
        todo!()
    }

    pub fn archetype_count(&self) -> usize {
        todo!()
    }

    pub fn alive_count(&self) -> usize {
        todo!()
    }
}
