//! Project 30: Archetype Entity Component System (ECS)

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    pub id: u32,
    pub gen: u32,
}

struct Archetype {
    types: Vec<TypeId>,
    entities: Vec<Entity>,
    columns: Vec<Vec<Box<dyn Any>>>,
}

impl Archetype {
    fn col_index(&self, tid: TypeId) -> Option<usize> {
        self.types.iter().position(|&t| t == tid)
    }
}

#[derive(Default)]
pub struct World {
    generations: Vec<u32>,
    locations: Vec<Option<(usize, usize)>>,
    archetypes: Vec<Archetype>,
    archetype_map: HashMap<Vec<TypeId>, usize>,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc_entity(&mut self) -> Entity {
        if let Some((idx, loc)) = self.locations.iter().enumerate().find(|(_, l)| l.is_none()) {
            let _ = loc;
            let gen = self.generations[idx];
            Entity { id: idx as u32, gen }
        } else {
            let idx = self.generations.len() as u32;
            self.generations.push(0);
            self.locations.push(None);
            Entity { id: idx, gen: 0 }
        }
    }

    fn get_or_create_archetype(&mut self, mut types: Vec<TypeId>) -> usize {
        types.sort();
        types.dedup();
        if let Some(&idx) = self.archetype_map.get(&types) {
            return idx;
        }
        let col_count = types.len();
        let idx = self.archetypes.len();
        self.archetypes.push(Archetype {
            types: types.clone(),
            entities: Vec::new(),
            columns: (0..col_count).map(|_| Vec::new()).collect(),
        });
        self.archetype_map.insert(types, idx);
        idx
    }

    pub fn spawn_one<T: 'static>(&mut self, component: T) -> Entity {
        let entity = self.alloc_entity();
        let tid = TypeId::of::<T>();
        let arch_idx = self.get_or_create_archetype(vec![tid]);
        let arch = &mut self.archetypes[arch_idx];
        let row = arch.entities.len();
        arch.entities.push(entity);
        arch.columns[0].push(Box::new(component));
        self.locations[entity.id as usize] = Some((arch_idx, row));
        entity
    }

    pub fn spawn_pair<A: 'static, B: 'static>(&mut self, a: A, b: B) -> Entity {
        let tid_a = TypeId::of::<A>();
        let tid_b = TypeId::of::<B>();
        assert_ne!(tid_a, tid_b, "spawn_pair requires distinct component types");
        let entity = self.alloc_entity();
        let arch_idx = self.get_or_create_archetype(vec![tid_a, tid_b]);
        let arch = &mut self.archetypes[arch_idx];
        let row = arch.entities.len();
        arch.entities.push(entity);
        let col_a = arch.col_index(tid_a).unwrap();
        let col_b = arch.col_index(tid_b).unwrap();
        arch.columns[col_a].push(Box::new(a));
        arch.columns[col_b].push(Box::new(b));
        self.locations[entity.id as usize] = Some((arch_idx, row));
        entity
    }

    fn resolve(&self, entity: Entity) -> Option<(usize, usize)> {
        let idx = entity.id as usize;
        if self.generations.get(idx).copied() != Some(entity.gen) {
            return None;
        }
        self.locations.get(idx).copied().flatten()
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        let Some((arch_idx, row)) = self.resolve(entity) else {
            return false;
        };
        let arch = &mut self.archetypes[arch_idx];
        let last_row = arch.entities.len() - 1;
        arch.entities.swap_remove(row);
        for col in &mut arch.columns {
            col.swap_remove(row);
        }
        if row < last_row {
            let moved = arch.entities[row];
            self.locations[moved.id as usize] = Some((arch_idx, row));
        }
        self.locations[entity.id as usize] = None;
        self.generations[entity.id as usize] = self.generations[entity.id as usize].wrapping_add(1);
        true
    }

    pub fn get<T: 'static>(&self, entity: Entity) -> Option<&T> {
        let (arch_idx, row) = self.resolve(entity)?;
        let arch = &self.archetypes[arch_idx];
        let col = arch.col_index(TypeId::of::<T>())?;
        arch.columns[col][row].downcast_ref::<T>()
    }

    pub fn get_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        let (arch_idx, row) = self.resolve(entity)?;
        let arch = &mut self.archetypes[arch_idx];
        let col = arch.col_index(TypeId::of::<T>())?;
        arch.columns[col][row].downcast_mut::<T>()
    }

    pub fn query_one<T: 'static>(&self) -> Vec<(Entity, &T)> {
        let tid = TypeId::of::<T>();
        let mut out = Vec::new();
        for arch in &self.archetypes {
            if let Some(col) = arch.col_index(tid) {
                for (row, &ent) in arch.entities.iter().enumerate() {
                    out.push((ent, arch.columns[col][row].downcast_ref::<T>().unwrap()));
                }
            }
        }
        out
    }

    pub fn query_pair_mut<A: 'static, B: 'static>(
        &mut self,
        mut f: impl FnMut(Entity, &mut A, &B),
    ) {
        let tid_a = TypeId::of::<A>();
        let tid_b = TypeId::of::<B>();
        assert_ne!(tid_a, tid_b, "query_pair_mut requires distinct component types");
        for arch in &mut self.archetypes {
            let (Some(ca), Some(cb)) = (arch.col_index(tid_a), arch.col_index(tid_b)) else {
                continue;
            };
            let (col_a, col_b) = if ca < cb {
                let (left, right) = arch.columns.split_at_mut(cb);
                (&mut left[ca], &right[0])
            } else {
                let (left, right) = arch.columns.split_at_mut(ca);
                (&mut right[0], &left[cb])
            };
            for (row, &ent) in arch.entities.iter().enumerate() {
                let a = col_a[row].downcast_mut::<A>().unwrap();
                let b = col_b[row].downcast_ref::<B>().unwrap();
                f(ent, a, b);
            }
        }
    }

    pub fn archetype_count(&self) -> usize {
        self.archetypes.len()
    }

    pub fn alive_count(&self) -> usize {
        self.locations.iter().filter(|l| l.is_some()).count()
    }
}
