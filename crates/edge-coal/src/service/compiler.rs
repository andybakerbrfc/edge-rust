use crate::domain::ScriptError;
use crate::service::lexer::{Lexer, Literal, ParseError, TokenType};
use crate::service::operation::Operation;
use crate::service::program::{Body, Function, OFS_DEFAULT, OFS_RETURN, Program, Statement};
use crate::service::script_type::{Kind, ScriptType, ScriptTypeStore, TypeId};

const MAX_ERRORS: u32 = 200;
const MAX_NAME: usize = 64;
const MAX_PARMS: usize = 16;

struct Operator {
    name: &'static str,
    op: Operation,
    priority: i32,
    type_a: Kind,
    type_b: Kind,
    type_c: TypeId,
}

/// OPERATOR TABLE
const ALL_OPERATORS: [Operator; 35] = {
    use Kind::{Float, Function, String, Vector, Void};
    use Operation::*;

    const FLOAT: TypeId = TypeId::FLOAT;
    const STRING: TypeId = TypeId::STRING;
    const VECTOR: TypeId = TypeId::VECTOR;

    const fn operator(
        name: &'static str,
        op: Operation,
        priority: i32,
        type_a: Kind,
        type_b: Kind,
        type_c: TypeId,
    ) -> Operator {
        Operator { name, op, priority, type_a, type_b, type_c }
    }

    [
        operator("!", NotF, -1, Float, Void, FLOAT),
        operator("!", NotV, -1, Vector, Void, FLOAT),
        operator("!", NotS, -1, String, Void, FLOAT),
        operator("!", NotFnc, -1, Function, Void, FLOAT),
        // priority 1 is for function calls
        operator("^", PowerF, 2, Float, Float, FLOAT),
        operator("*", MulF, 2, Float, Float, FLOAT),
        operator("*", MulV, 2, Vector, Vector, FLOAT),
        operator("*", MulFv, 2, Float, Vector, VECTOR),
        operator("*", MulVf, 2, Vector, Float, VECTOR),
        operator("/", DivF, 2, Float, Float, FLOAT),
        operator("/", DivV, 2, Vector, Float, VECTOR),
        operator("%", ModF, 2, Float, Float, FLOAT),
        operator("+", AddF, 3, Float, Float, FLOAT),
        operator("+", AddV, 3, Vector, Vector, VECTOR),
        operator("+", AddS, 3, String, String, STRING),
        operator("+", AddSf, 3, String, Float, STRING),
        operator("+", AddSv, 3, String, Vector, STRING),
        operator("-", SubF, 3, Float, Float, FLOAT),
        operator("-", SubV, 3, Vector, Vector, VECTOR),
        operator("==", EqF, 4, Float, Float, FLOAT),
        operator("==", EqV, 4, Vector, Vector, FLOAT),
        operator("==", EqS, 4, String, String, FLOAT),
        operator("==", EqFnc, 4, Function, Function, FLOAT),
        operator("!=", NeF, 4, Float, Float, FLOAT),
        operator("!=", NeV, 4, Vector, Vector, FLOAT),
        operator("!=", NeS, 4, String, String, FLOAT),
        operator("!=", NeFnc, 4, Function, Function, FLOAT),
        operator("<=", Le, 4, Float, Float, FLOAT),
        operator(">=", Ge, 4, Float, Float, FLOAT),
        operator("<", Lt, 4, Float, Float, FLOAT),
        operator(">", Gt, 4, Float, Float, FLOAT),
        operator("&&", And, 5, Float, Float, FLOAT),
        operator("||", Or, 5, Float, Float, FLOAT),
        operator("&", BitAnd, 2, Float, Float, FLOAT),
        operator("|", BitOr, 2, Float, Float, FLOAT),
    ]
};

const TOP_PRIORITY: i32 = 6;
const NOT_PRIORITY: i32 = 1;

type Parsed<T> = Result<T, ParseError>;

/// Whether an earlier literal is used in place of a new one (`FindLiteral`).
///
/// C++ compared `y` and `z` of a vector at the wrong place, one and two bytes after `x`
/// (bug 31 in `docs/observed-bugs.md`).  So '0 0 0' is the same as each vector with zero
/// as `x`, and other vectors are never the same.
fn is_same(earlier: &Literal, new: &Literal) -> bool {
    match (earlier, new) {
        (Literal::Vector(earlier), Literal::Vector(new)) => {
            earlier[0].to_bits() == 0 && *new == [0.0; 3]
        }
        _ => earlier == new,
    }
}

/// A function, variable, constant, parameter, module or temporary value (`def_t`).
#[derive(Clone)]
struct Def {
    type_id: TypeId,
    name: String,
    /// Where the value is, as in `Statement`.
    ofs: i32,
    scope: usize,
    is_constant: bool,
    /// temporary can be re-used
    is_free_temp: bool,
    /// The scope of a module.
    module_scope: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum ScopeKind {
    Global,
    Function,
    Module,
}

/// Where names are valid.
struct Scope {
    kind: ScopeKind,
    /// functions, vars, constants, parameters
    names: Vec<usize>,
    /// The function or module.  parent scope is that of `def`
    def: Option<usize>,
}

const GLOBAL_SCOPE: usize = 0;
/// definition used for void return functions
const DEF_VOID: usize = 0;

/// Translates scripts to instructions (`compiling_c`).
///
/// It stays between scripts, because these can use the names of earlier ones.
pub(super) struct Compiler {
    lexer: Lexer,
    function_line: i32,

    /// parameter names (when parsing a function def).  The types of parameters can have
    /// parameters too, which replace these names, as in C++ (bug 33 in
    /// `docs/observed-bugs.md`).
    parm_names: Vec<String>,

    /// Of all scripts.
    error_count: u32,

    types: ScriptTypeStore,
    defs: Vec<Def>,
    scopes: Vec<Scope>,
    all_literals: Vec<(Literal, usize)>,

    /// all temporaries for current function
    temporaries: Vec<usize>,

    /// the function/module being parsed
    scope: usize,

    /// for tracking local variables vs temps
    locals_end: usize,
}

impl Default for Compiler {
    fn default() -> Compiler {
        let def_void = Def::new(TypeId::VOID, "VOID_SPACE", 0);
        let global_scope = Scope { kind: ScopeKind::Global, names: Vec::new(), def: None };
        Compiler {
            lexer: Lexer::new(b"", ""),
            function_line: 0,
            parm_names: vec![String::new(); MAX_PARMS],
            error_count: 0,
            types: ScriptTypeStore::default(),
            defs: vec![def_void],
            scopes: vec![global_scope],
            all_literals: Vec::new(),
            temporaries: Vec::new(),
            scope: GLOBAL_SCOPE,
            locals_end: 0,
        }
    }
}

impl Def {
    fn new(type_id: TypeId, name: &str, ofs: i32) -> Def {
        Def {
            type_id,
            name: name.to_owned(),
            ofs,
            scope: GLOBAL_SCOPE,
            is_constant: false,
            is_free_temp: false,
            module_scope: GLOBAL_SCOPE,
        }
    }
}

impl Compiler {
    /// compiles the text, adding definitions to the program.  Fails if this text or an
    /// earlier one has errors.
    pub(super) fn compile_file(
        &mut self,
        program: &mut Program,
        native_names: &[String],
        text: &[u8],
        file_name: &str,
    ) -> Result<(), ScriptError> {
        self.lexer = Lexer::new(text, file_name);
        self.function_line = 0;
        Parser { compiler: self, program, native_names }.parse_file();

        if self.error_count == 0 { Ok(()) } else { Err(ScriptError::Compile) }
    }
}

/// The compiler and what it needs for one script.
struct Parser<'a> {
    compiler: &'a mut Compiler,
    program: &'a mut Program,
    native_names: &'a [String],
}

impl Parser<'_> {
    fn parse_file(&mut self) {
        // read first token
        if self.compiler.lexer.next().is_err() {
            // C++ did not catch this exception
            self.recover();
        }

        while self.compiler.lexer.token_type != TokenType::Eof
            && self.compiler.error_count < MAX_ERRORS
        {
            self.compiler.scope = GLOBAL_SCOPE;

            // handle a previous error
            let result = if self.compiler.lexer.token_type == TokenType::Error {
                self.compiler.lexer.next()
            } else {
                self.glob_globals()
            };
            if result.is_err() {
                self.recover();
            }
        }
    }

    fn recover(&mut self) {
        self.compiler.error_count += 1;
        self.compiler.lexer.skip_past_error();
    }

    fn error(&self, message: &str) -> ParseError {
        self.compiler.lexer.error(message)
    }

    fn check(&mut self, text: &str) -> Parsed<bool> {
        self.compiler.lexer.check(text)
    }

    fn expect(&mut self, text: &str) -> Parsed<()> {
        self.compiler.lexer.expect(text)
    }

    fn token_text(&self) -> String {
        self.compiler.lexer.token_text()
    }

    /// Whether a statement ends here without a semicolon.
    fn is_end_of_statement(&self) -> bool {
        let lexer = &self.compiler.lexer;
        lexer.token_is_first || lexer.token_buf.first() == Some(&b'}')
    }

    fn end_of_statement(&mut self) -> Parsed<()> {
        // -AJA- optional semicolons
        if self.is_end_of_statement() { Ok(()) } else { self.expect(";") }
    }

    fn def(&self, def: usize) -> &Def {
        &self.compiler.defs[def]
    }

    fn type_of(&self, def: usize) -> TypeId {
        self.def(def).type_id
    }

    fn kind_of(&self, def: usize) -> Kind {
        self.compiler.types.kind(self.type_of(def))
    }

    fn ofs_of(&self, def: usize) -> i32 {
        self.def(def).ofs
    }

    /// Checks to see if the current token is a valid name
    fn parse_name(&mut self) -> Parsed<String> {
        if self.compiler.lexer.token_type != TokenType::Name {
            return Err(self.error(&format!("expected identifier, got {}", self.token_text())));
        }

        if self.compiler.lexer.token_buf.len() >= MAX_NAME - 1 {
            return Err(self.error("identifier too long"));
        }

        let name = self.token_text();
        self.compiler.lexer.next()?;
        Ok(name)
    }

    /// Parses a variable type, including field and functions types
    fn parse_type(&mut self) -> Parsed<TypeId> {
        let lexer = &self.compiler.lexer;
        let type_id = match lexer.token_buf.as_slice() {
            b"float" => TypeId::FLOAT,
            b"vector" => TypeId::VECTOR,
            b"string" => TypeId::STRING,
            b"void" => TypeId::VOID,
            _ => return Err(self.error(&format!("unknown type: {}", self.token_text()))),
        };
        self.compiler.lexer.next()?;

        if !self.check("(")? {
            return Ok(type_id);
        }

        // function type
        let mut parameters = Some(Vec::new());
        if !self.check(")")? {
            if self.check("...")? {
                parameters = None; // variable args
            } else {
                let mut types = Vec::new();
                loop {
                    let parameter = self.parse_type()?;
                    let name = self.parse_name()?;
                    self.add_parameter(&mut types, name, parameter)?;
                    if !self.check(",")? {
                        break;
                    }
                }
                parameters = Some(types);
            }

            self.expect(")")?;
        }

        Ok(self.compiler.types.find_type(ScriptType::function(type_id, parameters)))
    }

    fn add_parameter(
        &mut self,
        types: &mut Vec<TypeId>,
        name: String,
        type_id: TypeId,
    ) -> Parsed<()> {
        if types.len() >= MAX_PARMS {
            return Err(self.error(&format!("too many parameters (over {MAX_PARMS})")));
        }
        self.compiler.parm_names[types.len()] = name;
        types.push(type_id);
        Ok(())
    }

    fn emit_code(&mut self, op: Operation, a: i32, b: i32, c: i32) -> usize {
        // TODO: if last statement was OP_NULL, overwrite it instead of
        //       creating a new one.

        let line = (self.compiler.lexer.source_line - self.compiler.function_line) as i16;
        self.program.statements.push(Statement { op, line, a, b, c });
        self.program.statements.len() - 1
    }

    fn emit_move(&mut self, type_id: TypeId, a: i32, b: i32) {
        let op = match self.compiler.types.kind(type_id) {
            Kind::String => Operation::MoveS,
            Kind::Vector => Operation::MoveV,
            _ => Operation::MoveF,
        };
        self.emit_code(op, a, b, 0);
    }

    /// Lets the jump `patch` continue after the last instruction.
    fn patch_to_here(&mut self, patch: usize) {
        let here = self.emit_code(Operation::Null, 0, 0, 0);
        self.program.statements[patch].b = here as i32;
    }

    fn add_def(&mut self, def: Def) -> usize {
        self.compiler.defs.push(def);
        self.compiler.defs.len() - 1
    }

    fn new_global(&mut self, type_id: TypeId, name: &str) -> usize {
        let ofs = self.program.new_global(self.compiler.types.kind(type_id).size());
        self.add_def(Def::new(type_id, name, ofs))
    }

    fn new_local(&mut self, type_id: TypeId, name: &str) -> usize {
        let ofs = -(self.compiler.locals_end as i32 + 1);
        self.compiler.locals_end += self.compiler.types.kind(type_id).size();
        self.add_def(Def::new(type_id, name, ofs))
    }

    fn new_temporary(&mut self, type_id: TypeId) -> usize {
        let size = self.compiler.types.kind(type_id).size();
        let free = self.compiler.temporaries.iter().copied().find(|&var| {
            // make sure it fits
            self.kind_of(var).size() >= size && self.def(var).is_free_temp
        });
        if let Some(var) = free {
            // found a match, so re-use it!
            self.compiler.defs[var].is_free_temp = false;
            self.compiler.defs[var].type_id = type_id;
            return var;
        }

        let var = self.new_local(type_id, "");
        self.compiler.temporaries.push(var);
        var
    }

    fn free_temporaries(&mut self) {
        for &var in &self.compiler.temporaries {
            self.compiler.defs[var].is_free_temp = true;
        }
    }

    fn store_literal(&mut self, ofs: i32) {
        // a local variable, only after another error
        let Ok(ofs) = usize::try_from(ofs) else {
            return;
        };
        match &self.compiler.lexer.literal {
            Literal::String(text) => {
                self.program.globals[ofs] = self.program.internalise_string(text);
            }
            Literal::Float(value) => self.program.globals[ofs] = *value,
            Literal::Vector(value) => {
                self.program.globals[ofs..ofs + 3].copy_from_slice(value);
            }
        }
    }

    fn exp_literal(&mut self) -> Parsed<usize> {
        // Looks for a preexisting constant
        // check for a constant with the same value
        let literal = self.compiler.lexer.literal.clone();
        let found = self.compiler.all_literals.iter().find(|(value, _)| is_same(value, &literal));
        let cn = match found {
            Some(&(_, cn)) => cn,
            None => {
                // allocate a new one
                let cn = self.new_global(literal.type_id(), "CONSTANT VALUE");
                self.compiler.defs[cn].is_constant = true;
                // literals are "scope-less"

                // copy the literal to the global area
                self.store_literal(self.ofs_of(cn));

                self.compiler.all_literals.push((literal, cn));
                cn
            }
        };

        self.compiler.lexer.next()?;
        Ok(cn)
    }

    fn exp_function_call(&mut self, func: usize) -> Parsed<usize> {
        let t = self.compiler.types.get(self.type_of(func)).clone();

        if t.kind != Kind::Function {
            return Err(self.error("not a function before ()"));
        }

        // evaluate all parameters
        let mut exprs = Vec::new();

        // a call without any is not checked, as in C++ (bug 35 in `docs/observed-bugs.md`)
        if !self.check(")")? {
            // a function with variable args cannot be called with any
            let parm_num = t.parameters.as_ref().map_or(-1, |types| types.len() as i32);
            let types = t.parameters.unwrap_or_default();
            loop {
                let Some(&wanted) = types.get(exprs.len()) else {
                    let message = format!("too many parameters (expected {parm_num})");
                    return Err(self.error(&message));
                };

                let e = self.exp_expression(TOP_PRIORITY)?;

                if self.type_of(e) != wanted || wanted == TypeId::VOID {
                    let message = format!("type mismatch on parameter {}", exprs.len() + 1);
                    return Err(self.error(&message));
                }

                exprs.push(e);
                if !self.check(",")? {
                    break;
                }
            }

            self.expect(")")?;

            if exprs.len() != types.len() {
                return Err(self.error(&format!("too few parameters (needed {parm_num})")));
            }
        }

        let has_result = self.compiler.types.kind(t.return_type) != Kind::Void;
        let result = has_result.then(|| self.new_temporary(t.return_type));

        // copy parameters
        let mut parm_ofs = 0;
        for &e in &exprs {
            let kind = self.kind_of(e);
            let op = if kind == Kind::Vector { Operation::ParmV } else { Operation::ParmF };
            self.emit_code(op, self.ofs_of(e), parm_ofs, 0);
            parm_ofs += kind.size() as i32;
        }

        // Note: local vars are setup where they are declared, and
        //       temporaries do not need any default value.

        self.emit_code(Operation::Call, self.ofs_of(func), exprs.len() as i32, 0);

        let Some(result) = result else {
            return Ok(DEF_VOID);
        };
        self.emit_move(t.return_type, OFS_RETURN, self.ofs_of(result));
        Ok(result)
    }

    fn stat_return(&mut self) -> Parsed<()> {
        // code outside of functions has no return
        let func_def = self.compiler.scopes[self.compiler.scope].def.unwrap_or(DEF_VOID);
        let return_type = self.compiler.types.get(self.type_of(func_def)).return_type;

        if self.is_end_of_statement() || self.check(";")? {
            if return_type != TypeId::VOID {
                return Err(self.error("missing value for return"));
            }

            self.emit_code(Operation::Ret, 0, 0, 0);
            return Ok(());
        }

        let e = self.exp_expression(TOP_PRIORITY)?;

        if return_type == TypeId::VOID {
            return Err(self.error("return with value in void function"));
        }

        if return_type != self.type_of(e) {
            return Err(self.error("type mismatch for return"));
        }

        self.emit_move(return_type, self.ofs_of(e), OFS_RETURN);

        self.emit_code(Operation::Ret, 0, 0, 0);

        self.end_of_statement()
    }

    fn find_def(
        &self,
        type_id: Option<TypeId>,
        name: &str,
        scope: usize,
    ) -> Parsed<Option<usize>> {
        let mut names = self.compiler.scopes[scope].names.iter().copied();
        let Some(def) = names.rfind(|&def| self.def(def).name == name) else {
            return Ok(None);
        };

        if type_id.is_some_and(|type_id| type_id != self.type_of(def)) {
            return Err(self.error(&format!("type mismatch on redeclaration of {name}")));
        }

        Ok(Some(def))
    }

    fn declare_def(&mut self, type_id: TypeId, name: &str, scope: usize) -> Parsed<usize> {
        // A new def will be allocated if it can't be found

        if let Some(def) = self.find_def(Some(type_id), name, scope)? {
            return Ok(def);
        }

        // allocate a new def

        let def = if self.compiler.scopes[scope].kind == ScopeKind::Function {
            self.new_local(type_id, name)
        } else {
            self.new_global(type_id, name)
        };

        // link into list
        self.add_to_scope(def, scope);
        Ok(def)
    }

    fn add_to_scope(&mut self, def: usize, scope: usize) {
        self.compiler.defs[def].scope = scope;
        self.compiler.scopes[scope].names.push(def);
    }

    fn exp_var_value(&mut self) -> Parsed<usize> {
        let name = self.parse_name()?;

        // look through the defs
        let mut scope = self.compiler.scope;
        loop {
            if let Some(def) = self.find_def(None, &name, scope)? {
                return Ok(def);
            }

            // move to outer scope
            match self.compiler.scopes[scope].def {
                Some(def) => scope = self.def(def).scope,
                None => return Err(self.error(&format!("unknown identifier: {name}"))),
            }
        }
    }

    fn exp_term(&mut self) -> Parsed<usize> {
        // if the token is a literal, allocate a constant for it
        if self.compiler.lexer.token_type == TokenType::Literal {
            return self.exp_literal();
        }

        if self.compiler.lexer.token_type == TokenType::Name {
            return self.exp_var_value();
        }

        if self.check("(")? {
            let e = self.exp_expression(TOP_PRIORITY)?;
            self.expect(")")?;
            return Ok(e);
        }

        // unary operator?

        for op in ALL_OPERATORS.iter().filter(|op| op.priority == -1) {
            if !self.check(op.name)? {
                continue;
            }

            let e = self.exp_expression(NOT_PRIORITY)?;
            let kind = self.kind_of(e);
            let variant =
                ALL_OPERATORS.iter().find(|other| other.name == op.name && other.type_a == kind);
            let Some(variant) = variant else {
                return Err(self.error(&format!("type mismatch for {}", op.name)));
            };

            let result = self.new_temporary(variant.type_c);

            self.emit_code(variant.op, self.ofs_of(e), 0, self.ofs_of(result));

            return Ok(result);
        }

        Err(self.error(&format!("expected value, got {}", self.token_text())))
    }

    fn exp_short_circuit(&mut self, e: usize, op: &Operator) -> Parsed<usize> {
        if self.kind_of(e) != Kind::Float {
            return Err(self.error(&format!("type mismatch for {}", op.name)));
        }

        // Instruction stream for &&
        //
        //		... calc a ...
        //		MOVE a --> c
        //		IF c == 0 GOTO label
        //		... calc b ...
        //		MOVE b --> c
        //		label:

        let result = self.new_temporary(op.type_c);
        let result_ofs = self.ofs_of(result);

        self.emit_code(Operation::MoveF, self.ofs_of(e), result_ofs, 0);

        let jump = if op.op == Operation::And { Operation::IfNot } else { Operation::If };
        let patch = self.emit_code(jump, result_ofs, 0, 0);

        let e2 = self.exp_expression(op.priority - 1)?;
        if self.kind_of(e2) != Kind::Float {
            return Err(self.error(&format!("type mismatch for {}", op.name)));
        }

        self.emit_code(Operation::MoveF, self.ofs_of(e2), result_ofs, 0);

        self.patch_to_here(patch);

        Ok(result)
    }

    fn exp_field_query(&mut self, e: usize) -> Parsed<usize> {
        let name = self.parse_name()?;

        match self.kind_of(e) {
            Kind::Vector => Err(self.error("vector x/y/z access not yet implemented")),
            Kind::Module => match self.find_def(None, &name, self.def(e).module_scope)? {
                Some(def) => Ok(def),
                None => {
                    let message = format!("unknown identifier: {}.{name}", self.def(e).name);
                    Err(self.error(&message))
                }
            },
            _ => Err(self.error("type mismatch with . operator")),
        }
    }

    fn exp_expression(&mut self, priority: i32) -> Parsed<usize> {
        if priority == 0 {
            return self.exp_term();
        }

        let mut e = self.exp_expression(priority - 1)?;

        if priority == 1 {
            return Ok(self.exp_fields_and_call(e)?.0);
        }

        // loop through a sequence of same-priority operators
        'next: loop {
            for (n, op) in ALL_OPERATORS.iter().enumerate() {
                if op.priority != priority || !self.check(op.name)? {
                    continue;
                }

                if matches!(op.op, Operation::And | Operation::Or) {
                    e = self.exp_short_circuit(e, op)?;
                    continue 'next;
                }

                let e2 = self.exp_expression(priority - 1)?;

                // type check

                let (type_a, type_b) = (self.kind_of(e), self.kind_of(e2));
                let variant = ALL_OPERATORS[n..]
                    .iter()
                    .take_while(|variant| variant.name == op.name)
                    .find(|variant| variant.type_a == type_a && variant.type_b == type_b);
                let Some(variant) = variant else {
                    return Err(self.error(&format!("type mismatch for {}", op.name)));
                };

                let result = self.new_temporary(variant.type_c);

                let (a, b) = (self.ofs_of(e), self.ofs_of(e2));
                self.emit_code(variant.op, a, b, self.ofs_of(result));

                e = result;
                continue 'next;
            }
            return Ok(e);
        }
    }

    /// The operators of priority 1.  Returns false for a function call, because nothing
    /// can be assigned to it.
    fn exp_fields_and_call(&mut self, mut e: usize) -> Parsed<(usize, bool)> {
        while self.check(".")? {
            e = self.exp_field_query(e)?;
        }

        if self.check("(")? {
            return Ok((self.exp_function_call(e)?, false));
        }
        Ok((e, true))
    }

    fn condition(&mut self) -> Parsed<usize> {
        self.expect("(")?;
        let e = self.exp_expression(TOP_PRIORITY)?;
        self.expect(")")?;
        Ok(e)
    }

    fn stat_if_else(&mut self) -> Parsed<()> {
        let e = self.condition()?;

        let mut patch = self.emit_code(Operation::IfNot, self.ofs_of(e), 0, 0);

        self.stat_statement(false)?;
        self.free_temporaries();

        if self.check("else")? {
            // use GOTO to skip over the else statements
            let patch2 = self.emit_code(Operation::Goto, 0, 0, 0);

            self.patch_to_here(patch);

            patch = patch2;

            self.stat_statement(false)?;
            self.free_temporaries();
        }

        self.patch_to_here(patch);
        Ok(())
    }

    fn stat_assert(&mut self) -> Parsed<()> {
        // TODO: only internalise the filename ONCE
        let source_file = self.compiler.lexer.source_file.clone();
        let file_str = self.program.internalise_string(source_file.as_bytes()) as i32;
        let line_num = self.compiler.lexer.source_line;

        let e = self.condition()?;

        let patch = self.emit_code(Operation::If, self.ofs_of(e), 0, 0);

        self.emit_code(Operation::Error, file_str, line_num, 0);
        self.free_temporaries();

        self.patch_to_here(patch);
        Ok(())
    }

    fn stat_while_loop(&mut self) -> Parsed<()> {
        let begin = self.emit_code(Operation::Null, 0, 0, 0);

        let e = self.condition()?;

        let patch = self.emit_code(Operation::IfNot, self.ofs_of(e), 0, 0);

        self.stat_statement(false)?;
        self.free_temporaries();

        self.emit_code(Operation::Goto, 0, begin as i32, 0);

        self.patch_to_here(patch);
        Ok(())
    }

    fn stat_repeat_loop(&mut self) -> Parsed<()> {
        let begin = self.emit_code(Operation::Null, 0, 0, 0);

        self.stat_statement(false)?;
        self.free_temporaries();

        self.expect("until")?;
        self.expect("(")?;

        let e = self.exp_expression(TOP_PRIORITY)?;

        self.emit_code(Operation::IfNot, self.ofs_of(e), begin as i32, 0);

        self.expect(")")?;

        self.end_of_statement()
    }

    fn stat_for_loop(&mut self) -> Parsed<()> {
        self.expect("(")?;

        let var_name = self.parse_name()?;

        let var = self.find_def(Some(TypeId::FLOAT), &var_name, self.compiler.scope)?;
        let Some(var) = var.filter(|&var| !self.def(var).is_constant) else {
            return Err(self.error(&format!("unknown variable in for loop: {var_name}")));
        };
        let var_ofs = self.ofs_of(var);

        self.expect("=")?;

        let e1 = self.exp_expression(TOP_PRIORITY)?;
        if self.type_of(e1) != TypeId::FLOAT {
            return Err(self.error("type mismatch in for loop"));
        }

        // assign first value to the variable
        self.emit_code(Operation::MoveF, self.ofs_of(e1), var_ofs, 0);

        self.expect(",")?;

        let e2 = self.exp_expression(TOP_PRIORITY)?;
        if self.type_of(e2) != TypeId::FLOAT {
            return Err(self.error("type mismatch in for loop"));
        }

        // create local to contain second value
        let target = self.new_local(TypeId::FLOAT, "");
        let target_ofs = self.ofs_of(target);
        self.emit_code(Operation::MoveF, self.ofs_of(e2), target_ofs, 0);

        self.expect(")")?;

        let cond_temp = self.new_temporary(TypeId::FLOAT);
        let cond_ofs = self.ofs_of(cond_temp);

        let begin = self.emit_code(Operation::Le, var_ofs, target_ofs, cond_ofs);
        let patch = self.emit_code(Operation::IfNot, cond_ofs, 0, 0);

        self.stat_statement(false)?;
        self.free_temporaries();

        // increment the variable
        self.emit_code(Operation::Inc, var_ofs, 0, var_ofs);
        self.emit_code(Operation::Goto, 0, begin as i32, 0);

        self.patch_to_here(patch);
        Ok(())
    }

    fn stat_assignment(&mut self, e: usize) -> Parsed<()> {
        if self.def(e).is_constant {
            return Err(self.error("assignment to a constant"));
        }

        let e2 = self.exp_expression(TOP_PRIORITY)?;

        if self.type_of(e2) != self.type_of(e) {
            return Err(self.error("type mismatch in assignment"));
        }

        self.emit_move(self.type_of(e), self.ofs_of(e2), self.ofs_of(e));
        Ok(())
    }

    fn stat_statement(&mut self, allow_def: bool) -> Parsed<()> {
        if allow_def && self.check("var")? {
            return self.glob_variable();
        }

        if allow_def && self.check("function")? {
            return Err(self.error("functions must be global"));
        }

        if allow_def && self.check("constant")? {
            return Err(self.error("constants must be global"));
        }

        if self.check("{")? {
            loop {
                self.stat_statement(true)?;
                self.free_temporaries();
                if self.check("}")? {
                    return Ok(());
                }
            }
        }

        if self.check("return")? {
            return self.stat_return();
        }

        if self.check("if")? {
            return self.stat_if_else();
        }

        if self.check("assert")? {
            return self.stat_assert();
        }

        if self.check("while")? {
            return self.stat_while_loop();
        }

        if self.check("repeat")? {
            return self.stat_repeat_loop();
        }

        if self.check("for")? {
            return self.stat_for_loop();
        }

        let term = self.exp_term()?;
        let (e, lvalue) = self.exp_fields_and_call(term)?;

        // lvalue is false for a plain function call

        if lvalue {
            self.expect("=")?;

            self.stat_assignment(e)?;
        }

        self.end_of_statement()
    }

    /// Returns the code of the function.
    fn glob_function_body(
        &mut self,
        func_def: usize,
        parameters: &[TypeId],
        func_name: &str,
    ) -> Parsed<Body> {
        self.compiler.temporaries.clear();

        self.compiler.function_line = self.compiler.lexer.source_line;

        // check for native function definition
        if self.check("native")? {
            let scope = self.def(func_def).scope;
            let module = match self.compiler.scopes[scope].def {
                Some(def) => format!("{}.", self.def(def).name),
                None => String::new(),
            };
            let full_name = format!("{module}{func_name}");
            return match self.native_names.iter().position(|name| *name == full_name) {
                Some(native) => Ok(Body::Native(native)),
                None => {
                    // fix scope (must not stay in function scope)
                    self.compiler.scope = scope;

                    Err(self.error(&format!("no such native function: {full_name}")))
                }
            };
        }

        // create the parmeters as locals
        for (i, &type_id) in parameters.iter().enumerate() {
            let name = self.compiler.parm_names[i].clone();
            if self.find_def(Some(type_id), &name, self.compiler.scope)?.is_some() {
                return Err(self.error(&format!("parameter {name} redeclared")));
            }

            self.declare_def(type_id, &name, self.compiler.scope)?;
        }

        let code = self.emit_code(Operation::Null, 0, 0, 0);

        // parse regular statements
        self.expect("{")?;

        while !self.check("}")? {
            // handle a previous error
            let result = if self.compiler.lexer.token_type == TokenType::Error {
                self.compiler.lexer.next()
            } else {
                self.stat_statement(true)
            };
            if result.is_err() {
                self.recover();
            }

            if self.compiler.lexer.token_type == TokenType::Eof {
                return Err(self.error("unfinished function body (hit EOF)"));
            }

            self.free_temporaries();
        }

        let last = self.program.statements.last();
        if last.is_none_or(|st| st.op != Operation::Ret) {
            let return_type = self.compiler.types.get(self.type_of(func_def)).return_type;
            if return_type == TypeId::VOID {
                self.emit_code(Operation::Ret, 0, 0, 0);
            } else {
                let message = format!("missing return at end of function {func_name}");
                return Err(self.error(&message));
            }
        }

        Ok(Body::Script(code))
    }

    fn glob_function(&mut self) -> Parsed<()> {
        let func_name = self.parse_name()?;

        self.expect("(")?;

        let mut parameters = Vec::new();
        if !self.check(")")? {
            loop {
                if parameters.len() >= MAX_PARMS {
                    return Err(self.error(&format!("too many parameters (over {MAX_PARMS})")));
                }

                let name = self.parse_name()?;
                self.compiler.parm_names[parameters.len()] = name;

                // parameter type (defaults to float)
                let type_id = if self.check(":")? { self.parse_type()? } else { TypeId::FLOAT };
                parameters.push(type_id);

                if !self.check(",")? {
                    break;
                }
            }

            self.expect(")")?;
        }

        // return type (defaults to void)
        let return_type = if self.check(":")? { self.parse_type()? } else { TypeId::VOID };

        let func_type = ScriptType::function(return_type, Some(parameters.clone()));
        let func_type = self.compiler.types.find_type(func_type);

        let def = self.declare_def(func_type, &func_name, self.compiler.scope)?;

        self.expect("=")?;

        // fill in the dfunction
        let index = self.program.functions.len();
        // it is a local variable only after another error
        if let Ok(ofs) = usize::try_from(self.ofs_of(def)) {
            self.program.globals[ofs] = index as f64;
        }

        let mut parm_ofs = Vec::new();
        let mut stack_ofs = 0;
        for &type_id in &parameters {
            parm_ofs.push(stack_ofs);
            if type_id != TypeId::VOID {
                stack_ofs += self.compiler.types.kind(type_id).size();
            }
        }

        // After an error in its body, the function does nothing: statement #0 is a return.
        self.program.functions.push(Function {
            name: func_name.clone(),
            source_file: self.compiler.lexer.source_file.clone(),
            source_line: self.compiler.lexer.source_line,
            parm_ofs,
            locals_end: 0,
            body: Body::Script(0),
            last_statement: 0,
        });

        // parms are "realloc'd" by DeclareDef in FunctionBody
        self.compiler.locals_end = 0;

        let old_scope = self.compiler.scope;
        self.compiler.scopes.push(Scope {
            kind: ScopeKind::Function,
            names: Vec::new(),
            def: Some(def),
        });
        self.compiler.scope = self.compiler.scopes.len() - 1;
        let body = self.glob_function_body(def, &parameters, &func_name)?;
        self.compiler.scope = old_scope;

        let function = &mut self.program.functions[index];
        function.body = body;
        function.last_statement = self.program.statements.len() - 1;
        function.locals_end = self.compiler.locals_end;
        Ok(())
    }

    fn glob_variable(&mut self) -> Parsed<()> {
        let var_name = self.parse_name()?;

        let type_id = if self.check(":")? { self.parse_type()? } else { TypeId::FLOAT };

        let def = self.declare_def(type_id, &var_name, self.compiler.scope)?;
        let ofs = self.ofs_of(def);

        if self.def(def).is_constant {
            return Err(self.error(&format!("{var_name} previously defined as a constant")));
        }

        if self.check("=")? {
            // global variables can only be initialised with a constant
            if ofs > 0 {
                if self.compiler.lexer.token_type != TokenType::Literal {
                    let message = format!("expected value for var, got {}", self.token_text());
                    return Err(self.error(&message));
                }

                if self.compiler.lexer.literal.type_id() != type_id {
                    return Err(self.error(&format!("type mismatch for {var_name}")));
                }

                self.store_literal(ofs);

                self.compiler.lexer.next()?;
            } else {
                // local variables can take an expression
                // it is equivalent to: var XX ; XX = ...
                let e2 = self.exp_expression(TOP_PRIORITY)?;

                if self.type_of(e2) != type_id {
                    return Err(self.error(&format!("type mismatch for {var_name}")));
                }

                self.emit_move(type_id, self.ofs_of(e2), ofs);
            }
        } else {
            // set to default
            // global vars are already zero (via NewGlobal)
            if ofs < 0 {
                self.emit_move(type_id, OFS_DEFAULT, ofs);
            }
        }

        self.end_of_statement()
    }

    fn glob_constant(&mut self) -> Parsed<()> {
        let const_name = self.parse_name()?;

        self.expect("=")?;

        if self.compiler.lexer.token_type != TokenType::Literal {
            let message = format!("expected value for constant, got {}", self.token_text());
            return Err(self.error(&message));
        }

        let type_id = self.compiler.lexer.literal.type_id();
        let cn = self.declare_def(type_id, &const_name, self.compiler.scope)?;

        self.compiler.defs[cn].is_constant = true;

        self.store_literal(self.ofs_of(cn));

        self.compiler.lexer.next()?;

        self.end_of_statement()
    }

    fn glob_module(&mut self) -> Parsed<()> {
        if self.compiler.scope != GLOBAL_SCOPE {
            return Err(self.error("modules cannot contain other modules"));
        }

        let mod_name = self.parse_name()?;

        let module = match self.find_def(Some(TypeId::MODULE), &mod_name, GLOBAL_SCOPE)? {
            Some(def) => self.def(def).module_scope,
            None => {
                // a module has no value
                let def = self.add_def(Def::new(TypeId::MODULE, &mod_name, OFS_DEFAULT));
                self.add_to_scope(def, GLOBAL_SCOPE);

                self.compiler.scopes.push(Scope {
                    kind: ScopeKind::Module,
                    names: Vec::new(),
                    def: Some(def),
                });
                let scope = self.compiler.scopes.len() - 1;
                self.compiler.defs[def].module_scope = scope;
                scope
            }
        };

        self.compiler.scope = module;

        self.expect("{")?;

        while !self.check("}")? {
            // handle a previous error
            let result = if self.compiler.lexer.token_type == TokenType::Error {
                self.compiler.lexer.next()
            } else {
                self.glob_globals()
            };
            if result.is_err() {
                self.recover();
            }

            if self.compiler.lexer.token_type == TokenType::Eof {
                return Err(self.error("unfinished module (hit EOF)"));
            }
        }

        self.compiler.scope = GLOBAL_SCOPE;
        Ok(())
    }

    fn glob_globals(&mut self) -> Parsed<()> {
        if self.check("function")? {
            return self.glob_function();
        }

        if self.check("var")? {
            return self.glob_variable();
        }

        if self.check("constant")? {
            return self.glob_constant();
        }

        if self.check("module")? {
            return self.glob_module();
        }

        Err(self.error(&format!("expected global definition, got {}", self.token_text())))
    }
}
