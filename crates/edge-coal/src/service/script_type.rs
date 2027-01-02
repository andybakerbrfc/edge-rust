/// The kinds of types (`etype_t`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Void,
    String,
    Float,
    Vector,
    Function,
    Module,
}

impl Kind {
    /// How many numbers a value needs.
    pub(super) fn size(self) -> usize {
        if self == Kind::Vector { 3 } else { 1 }
    }
}

/// The index of a type in a [`ScriptTypeStore`].  The same types have the same index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TypeId(usize);

impl TypeId {
    // simple types.  function types are dynamically allocated
    pub(super) const VOID: TypeId = TypeId(0);
    pub(super) const STRING: TypeId = TypeId(1);
    pub(super) const FLOAT: TypeId = TypeId(2);
    pub(super) const VECTOR: TypeId = TypeId(3);
    pub(super) const MODULE: TypeId = TypeId(4);
}

#[derive(Clone, PartialEq)]
pub(super) struct ScriptType {
    pub(super) kind: Kind,
    /// Only for functions.
    pub(super) return_type: TypeId,
    /// Only for functions.  `None` means variable args.
    pub(super) parameters: Option<Vec<TypeId>>,
}

impl ScriptType {
    fn simple(kind: Kind) -> ScriptType {
        ScriptType { kind, return_type: TypeId::VOID, parameters: Some(Vec::new()) }
    }

    pub(super) fn function(
        return_type: TypeId,
        parameters: Option<Vec<TypeId>>,
    ) -> ScriptType {
        ScriptType { kind: Kind::Function, return_type, parameters }
    }
}

pub(super) struct ScriptTypeStore {
    types: Vec<ScriptType>,
}

impl Default for ScriptTypeStore {
    fn default() -> ScriptTypeStore {
        // in the order of the constants in `TypeId`
        let simple = [Kind::Void, Kind::String, Kind::Float, Kind::Vector, Kind::Module];
        ScriptTypeStore { types: simple.map(ScriptType::simple).to_vec() }
    }
}

impl ScriptTypeStore {
    pub(super) fn get(&self, id: TypeId) -> &ScriptType {
        &self.types[id.0]
    }

    pub(super) fn kind(&self, id: TypeId) -> Kind {
        self.get(id).kind
    }

    /// Returns a preexisting complex type that matches the parm, or allocates
    /// a new one and copies it out.
    pub(super) fn find_type(&mut self, wanted: ScriptType) -> TypeId {
        let index = self.types.iter().position(|check| *check == wanted).unwrap_or_else(|| {
            // allocate a new one
            self.types.push(wanted);
            self.types.len() - 1
        });
        TypeId(index)
    }
}
