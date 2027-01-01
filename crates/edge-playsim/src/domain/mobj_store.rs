use edge_core::domain::{
    DynamicLightKind, GameEvent, MobjEvent, MobjId, Position, SectorId, SubsectorId, ThingType,
    ThingTypeId,
};

use crate::domain::{Mobj, MobjStoreError};

const TICRATE: i32 = 35;

/// A savegame with a higher number is damaged.  Without a limit, a single wrong number
/// could need all memory.
const MAX_SAVED_INDEX: u32 = 1 << 18;

/// All map objects of the level (`mobjlisthead` and `remove_queue`).
///
/// The newest object comes first.  The order matters for the gameplay, because the
/// objects think in this order.
///
/// Removed objects are kept for three seconds.  Others which refer to them can
/// still read them, and their sounds continue.
#[derive(Clone, Debug, Default)]
pub struct MobjStore {
    slots: Vec<Slot>,
    /// The positions of empty slots.
    free: Vec<u32>,
    first: Option<MobjId>,
    removed: Vec<MobjId>,
}

#[derive(Clone, Debug, Default)]
struct Slot {
    generation: u32,
    mobj: Option<Mobj>,
    // linked list (mobjlisthead)
    next: Option<MobjId>,
    previous: Option<MobjId>,
}

impl MobjStore {
    /// Creates a Map Object (MOBJ) at the specified location, with the
    /// specified type (given by DDF).
    ///
    /// This is the part of `P_MobjCreateObject` which does not need the map.  The
    /// caller finds the subsector and the properties, and links the object into
    /// the map.
    ///
    /// -ACB- 1998/08/02 Procedure written.
    pub fn create(
        &mut self,
        thing_type: ThingTypeId,
        definition: &ThingType,
        position: Position,
        subsector: SubsectorId,
        properties: SectorId,
        events: &mut Vec<GameEvent>,
    ) -> MobjId {
        let index = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() as u32 - 1
        });
        let id = MobjId { index, generation: self.slots[index as usize].generation };
        let mobj = Mobj::new(id, thing_type, definition, position, subsector, properties);

        events.push(GameEvent::Mobj { id, event: MobjEvent::Created(mobj.appearance()) });
        mobj.set_skin(definition.model_skin, events);
        // handle dynamic lights
        let light = &definition.lights[0];
        if light.kind != DynamicLightKind::None {
            mobj.set_light(light.radius, events);
            mobj.colour_light(light.colour, events);
        }

        self.link(id, mobj);
        id
    }

    /// Also finds removed objects, until they are deleted.
    pub fn get(&self, id: MobjId) -> Option<&Mobj> {
        let slot = self.slots.get(id.index as usize)?;
        slot.mobj.as_ref().filter(|_| slot.generation == id.generation)
    }

    /// Also finds removed objects, until they are deleted.
    pub fn get_mut(&mut self, id: MobjId) -> Option<&mut Mobj> {
        let slot = self.slots.get_mut(id.index as usize)?;
        slot.mobj.as_mut().filter(|_| slot.generation == id.generation)
    }

    /// The newest object (`mobjlisthead`).
    pub fn first(&self) -> Option<MobjId> {
        self.first
    }

    /// The object after this one (`mobj_t::next`).  Removed objects have none.
    pub fn after(&self, id: MobjId) -> Option<MobjId> {
        self.get(id)?;
        self.slots[id.index as usize].next
    }

    /// All objects in the level, the newest first.
    pub fn iter(&self) -> impl Iterator<Item = &Mobj> {
        let ids = std::iter::successors(self.first, |&id| self.after(id));
        ids.filter_map(|id| self.get(id))
    }

    /// Forgets references to removed objects (`mobj_t::ClearStaleRefs`).  Each
    /// object does this when it starts to think.
    pub fn clear_stale_references(&mut self, id: MobjId) {
        let Some(mobj) = self.get(id) else { return };
        let references = mobj.references().map(|other| self.present(other));
        if let Some(mobj) = self.get_mut(id) {
            mobj.set_references(references);
        }
    }

    /// The same reference, or `None` if the object was removed.
    fn present(&self, other: Option<MobjId>) -> Option<MobjId> {
        other.filter(|&other| self.get(other).is_some_and(|other| !other.is_removed()))
    }

    /// All objects for a savegame, the newest first.  Each one contains its identifier.
    ///
    /// Removed objects are not saved, so references to them are left out, as in
    /// `P_ClearAllStaleRefs`.
    pub fn saved(&self) -> Vec<Mobj> {
        let save = |mobj: &Mobj| {
            let mut mobj = mobj.clone();
            mobj.set_references(mobj.references().map(|other| self.present(other)));
            mobj.tunnel_hits = mobj.tunnel_hits.map(|other| self.present(other));
            mobj
        };
        self.iter().map(save).collect()
    }

    /// The objects of a savegame, in the order of [`MobjStore::saved`].  They keep their
    /// identifiers, so that other parts of the savegame can refer to them.
    ///
    /// Everything in a savegame can be damaged, so this checks all identifiers.  New
    /// objects never get an identifier which was used before saving.
    pub fn restore(mobjs: Vec<Mobj>) -> Result<MobjStore, MobjStoreError> {
        let mut store = MobjStore::default();
        // empty places continue after the highest generation
        let used = mobjs.iter().map(|mobj| mobj.id().generation);
        let generation = used.max().map_or(0, |highest| highest.saturating_add(1));
        // the oldest first, as each one becomes the head of the list
        for mobj in mobjs.into_iter().rev() {
            let id = mobj.id();
            if id.index >= MAX_SAVED_INDEX || id.generation == u32::MAX {
                return Err(MobjStoreError::InvalidId(id));
            }
            if mobj.is_removed() {
                return Err(MobjStoreError::Removed(id));
            }
            let index = id.index as usize;
            if index >= store.slots.len() {
                store.slots.resize_with(index + 1, Slot::default);
            }
            if store.slots[index].mobj.is_some() {
                return Err(MobjStoreError::DuplicateId(id));
            }
            store.slots[index].generation = id.generation;
            store.link(id, mobj);
        }
        for object in store.iter() {
            let references = object.references().into_iter().chain(object.tunnel_hits).flatten();
            for reference in references {
                if store.get(reference).is_none() {
                    let object = object.id();
                    return Err(MobjStoreError::UnknownReference { object, reference });
                }
            }
        }
        for (index, slot) in store.slots.iter_mut().enumerate().rev() {
            if slot.mobj.is_none() {
                slot.generation = generation;
                store.free.push(index as u32);
            }
        }
        Ok(store)
    }

    /// Tells the others about all objects.  These events come after
    /// [`Map::loaded`](crate::domain::Map::loaded).
    ///
    /// The skins and lights are not part of them, because only the renderer knows them.
    pub fn loaded(&self) -> Vec<GameEvent> {
        let created = |mobj: &Mobj| GameEvent::Mobj {
            id: mobj.id(),
            event: MobjEvent::Created(mobj.appearance()),
        };
        let mut events: Vec<GameEvent> = self.iter().map(created).collect();
        events.reverse();
        events
    }

    /// Removes the object from the play simulation: no longer thinks
    /// (`P_RemoveMobj`).
    ///
    /// The caller adds items to the queue for respawning, and unlinks the object
    /// from the map.
    pub fn remove(&mut self, id: MobjId, events: &mut Vec<GameEvent>) {
        let Some(mobj) = self.get_mut(id) else { return };
        // C++ writes a message to the debug file if it is removed twice.
        if mobj.is_removed() {
            return;
        }
        mobj.mark_removed(events);

        // set timer to keep in the remove queue ("IN LIMBO")
        mobj.fuse = TICRATE * 3;

        // remove from global list
        self.unlink(id);
        self.removed.push(id);
    }

    /// Removes all the mobjs in the remove_queue list, if their time is over
    /// (`P_RemoveQueuedMobjs`).  This is the end of each tic.
    ///
    /// C++ also waits until nothing refers to them.  A [`MobjId`] of a deleted
    /// object is harmless, so this is not necessary in Rust.
    ///
    /// -ES- 1999/10/24 Written.
    pub fn delete_removed(&mut self, events: &mut Vec<GameEvent>) {
        for id in std::mem::take(&mut self.removed) {
            let Some(mobj) = self.get_mut(id) else { continue };
            mobj.fuse -= 1;
            if mobj.fuse <= 0 {
                self.delete(id, events);
            } else {
                self.removed.push(id);
            }
        }
    }

    /// Deletes all objects at once, also those which were removed earlier
    /// (`P_RemoveAllMobjs`, and `P_RemoveQueuedMobjs` with `force_all`).
    pub fn clear(&mut self, events: &mut Vec<GameEvent>) {
        while let Some(id) = self.first {
            self.remove(id, events);
        }
        for id in std::mem::take(&mut self.removed) {
            self.delete(id, events);
        }
    }

    /// Puts the object into its empty place and into the list.
    fn link(&mut self, id: MobjId, mobj: Mobj) {
        //
        // -ACB- 1998/08/27 Mobj Linked-List Addition
        //
        // A useful way of cycling through the current things without
        // having to deref everything using thinkers.
        //
        // -AJA- 1999/09/15: now adds to _head_ of list (for speed).
        //
        let next = self.first.replace(id);
        if let Some(next) = next {
            self.slots[next.index as usize].previous = Some(id);
        }
        let slot = &mut self.slots[id.index as usize];
        slot.mobj = Some(mobj);
        slot.next = next;
        slot.previous = None;
    }

    fn unlink(&mut self, id: MobjId) {
        let slot = &mut self.slots[id.index as usize];
        let (next, previous) = (slot.next.take(), slot.previous.take());
        match previous {
            Some(previous) => self.slots[previous.index as usize].next = next,
            // no previous, must be first item
            None => self.first = next,
        }
        if let Some(next) = next {
            self.slots[next.index as usize].previous = previous;
        }
    }

    /// Finally destroy the map object (`DeleteMobj`).
    fn delete(&mut self, id: MobjId, events: &mut Vec<GameEvent>) {
        let slot = &mut self.slots[id.index as usize];
        if let Some(mobj) = slot.mobj.take() {
            // Sound might still be playing, so use remove the
            // link between object and effect
            mobj.stop_sounds(events);
        }
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(id.index);
    }
}
