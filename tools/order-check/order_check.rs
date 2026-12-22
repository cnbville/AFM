//! The order check: finds decimals added up in a random order, and ties a
//! random order settles (`ties.rs`).
//!
//! A `HashMap` or `HashSet` walks in a new order on every run, and decimals
//! added in another order can differ in the last bit. That bit once gave a
//! recruiting area to the other of two men with exactly equal ties, and the
//! same seed built another world (PR #1356). The same-seed test only fails
//! when such a tie happens to flip, so this reads the code instead.
//!
//! It is a compiler driver: cargo runs it in place of `rustc` for our own
//! crates (`run.py`), so it sees the real type of every expression, whatever
//! helper or adaptor the walk goes through. What it follows and what it
//! can't see are in README.md here.
//!
//! The words used below:
//! - A walk is "random" when it goes through a hash map or set, a channel,
//!   a directory listing, or work shared out over threads (rayon).
//! - A `Vec` filled by such a walk is random too, until it is sorted.
//! - Each function gets a summary (`Facts`): whether it hands back something
//!   in random order, which of its parameters it adds up, and which `&mut`
//!   parameters it adds decimals to. So a sum behind a helper is found at the
//!   call that hands it the random order, and so is a tie.
#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_span;

use rustc_ast::LitKind;
use rustc_driver::Compilation;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::{self as hir, BinOpKind, Expr, ExprKind, HirId, MatchSource, Pat, PatKind, QPath, StmtKind, UnOp};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeckResults, TypingEnv, Unnormalized};
use rustc_span::Span;
use rustc_span::def_id::{DefId, LOCAL_CRATE};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::process::ExitCode;

mod ties;

/// A hash map's order (or a set's, a channel's, a directory's).
const HASH: u64 = 1;
/// The order threads finish in.
const THREADS: u64 = 1 << 63;
/// An order that changes from run to run, as against a parameter's.
const REAL: u64 = HASH | THREADS;

/// What a function parameter's order is called inside its own function.
fn param_bit(i: usize) -> u64 {
    if i < 60 { 1 << (i + 1) } else { 0 }
}

/// Whose order a value has: its own (`own`) and that of the lists inside it
/// (`inner`, for a map of lists or a struct with a list).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Order {
    own: u64,
    inner: u64,
}

impl Order {
    fn or(self, o: Order) -> Order {
        Order { own: self.own | o.own, inner: self.inner | o.inner }
    }
    /// One element taken out of it.
    fn element(self) -> Order {
        Order { own: self.inner, inner: self.inner }
    }
    /// Kept inside something else.
    fn inside(self) -> Order {
        Order { own: 0, inner: self.own | self.inner }
    }
}

/// What the check knows about one function, for its callers.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Facts {
    ret: Order,
    /// Parameters whose items it adds up as decimals (`param_bit`).
    sums: u64,
    /// `&mut` parameters it adds decimals to (`param_bit`).
    adds_to: u64,
    /// Parameters it sorts (`param_bit`).
    sorts: u64,
    /// Parameters whose order settles a tie in it (`param_bit`).
    ties: u64,
}

/// The summaries of every function, ours and those of our crates below, by
/// the compiler's stable hash of the function's path. Fields that hold a
/// list in random order, and fields some code sorts, the same way.
#[derive(Default, PartialEq, Clone)]
struct Book {
    fns: BTreeMap<String, Facts>,
    random_fields: BTreeSet<String>,
    sorted_fields: BTreeSet<String>,
}

fn key(tcx: TyCtxt<'_>, id: DefId) -> String {
    format!("{:?}", tcx.def_path_hash(id).0)
}

impl Book {
    fn text(&self) -> String {
        let mut s = String::new();
        for (k, f) in &self.fns {
            if *f != Facts::default() {
                let Order { own, inner } = f.ret;
                s += &format!("fn {k} {own} {inner} {} {} {} {}\n", f.sums, f.adds_to, f.sorts, f.ties);
            }
        }
        for k in &self.random_fields {
            s += &format!("random {k}\n");
        }
        for k in &self.sorted_fields {
            s += &format!("sorted {k}\n");
        }
        s
    }
    fn read(&mut self, text: &str) {
        for l in text.lines() {
            let w: Vec<&str> = l.split(' ').collect();
            let n = |i: usize| w[i].parse::<u64>().unwrap_or(0);
            match w[0] {
                "fn" => {
                    let ret = Order { own: n(2), inner: n(3) };
                    self.fns.insert(w[1].into(), Facts { ret, sums: n(4), adds_to: n(5), sorts: n(6), ties: n(7) });
                }
                "random" => drop(self.random_fields.insert(w[1].into())),
                "sorted" => drop(self.sorted_fields.insert(w[1].into())),
                _ => {}
            }
        }
    }
}

/// A loop, or a closure a walk calls once an item.
struct Frame {
    order: u64,
    /// The names bound to the map's own key. A total kept per key
    /// (`out[k] += v`) gets one add a key, so its order can't matter.
    keys: HashSet<HirId>,
    /// The pattern that names the item (`ties.rs`).
    item: Option<HirId>,
}

/// Where a value lives: the local at its root and the keys used on the way.
#[derive(Clone, Default, Debug)]
struct Place {
    root: Option<HirId>,
    /// A `static` or something reached through one.
    global: bool,
    /// The local itself, no field or index on the way.
    bare: bool,
    keys: HashSet<HirId>,
}

struct Finding {
    span: Span,
    /// `sum` or `tie`.
    kind: &'static str,
    what: String,
}

struct Walk<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    tr: &'tcx TypeckResults<'tcx>,
    env: TypingEnv<'tcx>,
    book: &'a Book,
    names: &'a Names,
    order: HashMap<HirId, Order>,
    /// How many frames were open where a local was declared.
    depth: HashMap<HirId, usize>,
    /// A `&mut` local and the place it points into.
    alias: HashMap<HirId, Place>,
    /// An item of a walk and the list it came from (for `v.sort()` on each).
    from: HashMap<HirId, HirId>,
    /// A local worked out from a map's key alone (`let i = k.index()`).
    key_of: HashMap<HirId, HashSet<HirId>>,
    /// Locals whose decimal value is a whole number or a short fraction.
    exact: HashSet<HirId>,
    params: HashMap<HirId, usize>,
    /// The running value of an open `fold` or `reduce`, with its frame.
    running: HashMap<HirId, usize>,
    frames: Vec<Frame>,
    /// What a local is made of (`ties.rs`).
    vals: HashMap<HirId, ties::Val>,
    /// How the items of a list, and of a walk by its pattern, are told apart.
    shapes: HashMap<HirId, ties::Shape>,
    marks: HashMap<HirId, ties::Marks>,
    /// The tests round this place, with how many frames were open and
    /// whether they came out so.
    tests: Vec<(&'tcx Expr<'tcx>, usize, bool)>,
    /// How many frames were open where the innermost closure began: its
    /// `return` leaves only those after them.
    base: usize,
    facts: Facts,
    random_fields: BTreeSet<String>,
    sorted_fields: BTreeSet<String>,
    found: Vec<Finding>,
}

/// Paths of types and functions, worked out once.
#[derive(Default)]
struct Names {
    paths: RefCell<HashMap<DefId, String>>,
}

impl Names {
    fn path(&self, tcx: TyCtxt<'_>, id: DefId) -> String {
        self.paths
            .borrow_mut()
            .entry(id)
            .or_insert_with(|| {
                // The crate that defines it, then the path inside: the same
                // whichever way the code imports it.
                format!("{}{}", tcx.crate_name(id.krate), tcx.def_path(id).to_string_no_crate_verbose())
            })
            .clone()
    }
}

/// Iterators whose order changes from run to run.
fn random_iter(path: &str) -> bool {
    let last = path.rsplit("::").next().unwrap_or("");
    let table = path.contains("collections::hash::") || path.starts_with("hashbrown::");
    (table
        && matches!(
            last,
            "Iter"
                | "IterMut"
                | "IntoIter"
                | "Values"
                | "ValuesMut"
                | "IntoValues"
                | "Keys"
                | "IntoKeys"
                | "Drain"
                | "ExtractIf"
                | "Union"
                | "Intersection"
                | "Difference"
                | "SymmetricDifference"
        ))
        || (path.contains("::mpsc::") && matches!(last, "Iter" | "IntoIter" | "TryIter"))
        || (path.starts_with("std::fs::") && last == "ReadDir")
        || (path.starts_with("rayon") && last == "IterBridge")
}

fn hash_table(path: &str) -> bool {
    (path.contains("collections::hash::") || path.starts_with("hashbrown::"))
        && (path.ends_with("::HashMap") || path.ends_with("::HashSet"))
}

fn std_crate(path: &str) -> bool {
    ["std::", "core::", "alloc::"].iter().any(|p| path.starts_with(p))
}

const ELEMENT: [&str; 32] = [
    "first",
    "last",
    "first_mut",
    "last_mut",
    "get",
    "get_mut",
    "next",
    "next_back",
    "nth",
    "pop",
    "pop_front",
    "pop_back",
    "remove",
    "swap_remove",
    "entry",
    "or_default",
    "or_insert",
    "or_insert_with",
    "find",
    "max_by",
    "min_by",
    "max_by_key",
    "min_by_key",
    "max",
    "min",
    "peek",
    "front",
    "back",
    "get_or_insert_with",
    "find_map",
    "reduce",
    "and_modify",
];

impl<'a, 'tcx> Walk<'a, 'tcx> {
    fn path(&self, id: DefId) -> String {
        self.names.path(self.tcx, id)
    }

    /// The type with its aliases and `impl Trait`s opened.
    fn open(&self, t: Ty<'tcx>) -> Ty<'tcx> {
        let t = self.tcx.erase_and_anonymize_regions(t);
        self.tcx.try_normalize_erasing_regions(self.env, Unnormalized::new_wip(t)).unwrap_or(t)
    }

    fn ty(&self, e: &Expr<'tcx>) -> Ty<'tcx> {
        self.tr.expr_ty_opt(e).map_or(self.tcx.types.unit, |t| self.open(t))
    }

    fn local_ty(&self, id: HirId) -> Ty<'tcx> {
        self.tr.node_type_opt(id).map_or(self.tcx.types.unit, |t| self.open(t))
    }

    /// Whether the type walks a hash map: any of its adaptors' sources does.
    fn random_ty(&self, t: Ty<'tcx>) -> bool {
        let mut w = t.walk();
        while let Some(a) = w.next() {
            let Some(t) = a.as_type() else { continue };
            match t.kind() {
                ty::Closure(..) | ty::FnDef(..) | ty::FnPtr(..) => w.skip_current_subtree(),
                ty::Adt(d, _) if random_iter(&self.path(d.did())) => return true,
                _ => {}
            }
        }
        false
    }

    fn adt(&self, t: Ty<'tcx>) -> Option<String> {
        match t.peel_refs().kind() {
            ty::Adt(d, _) => Some(self.path(d.did())),
            _ => None,
        }
    }

    fn is_table(&self, t: Ty<'tcx>) -> bool {
        self.adt(t).is_some_and(|p| hash_table(&p))
    }

    /// Something with an order of its own: a list, a slice or an iterator.
    fn listy(&self, t: Ty<'tcx>) -> bool {
        let mut t = t;
        loop {
            match t.kind() {
                ty::Ref(_, u, _) => t = *u,
                ty::Slice(_) | ty::Array(..) | ty::Param(_) | ty::Alias(..) | ty::Dynamic(..) => return true,
                ty::Adt(d, args) => {
                    let p = self.path(d.did());
                    let last = p.rsplit("::").next().unwrap_or("");
                    if matches!(last, "Option" | "Result" | "Box" | "Rc" | "Arc" | "Cow" | "ControlFlow")
                        && std_crate(&p)
                    {
                        match args.types().find(|u| self.listy(*u)) {
                            Some(_) => return true,
                            None => return false,
                        }
                    }
                    return matches!(last, "Vec" | "VecDeque" | "LinkedList" | "SmallVec" | "ArrayVec")
                        || random_iter(&p)
                        || p.contains("::iter::")
                        || p.contains("::slice::")
                        || p.contains("::vec::")
                        || p.contains("::vec_deque::")
                        || p.starts_with("itertools::")
                        || p.starts_with("rayon::");
                }
                _ => return false,
            }
        }
    }

    /// Whether adding this type adds decimals.
    fn decimal(&self, t: Ty<'tcx>) -> bool {
        self.decimal_in(t, 0)
    }

    fn decimal_in(&self, t: Ty<'tcx>, deep: usize) -> bool {
        if deep > 3 {
            return false;
        }
        match t.kind() {
            ty::Float(_) => true,
            ty::Ref(_, u, _) => self.decimal_in(*u, deep),
            ty::Array(u, _) | ty::Slice(u) => self.decimal_in(*u, deep + 1),
            ty::Tuple(ts) => ts.iter().any(|u| self.decimal_in(u, deep + 1)),
            ty::Adt(d, args) => {
                let p = self.path(d.did());
                if std_crate(&p) {
                    return args.types().any(|u| self.decimal_in(u, deep + 1));
                }
                d.all_fields().any(|f| {
                    let u = self.tcx.type_of(f.did).instantiate(self.tcx, args).skip_normalization();
                    self.decimal_in(u, deep + 1)
                })
            }
            _ => false,
        }
    }

    fn local(&self, e: &Expr<'tcx>) -> Option<HirId> {
        match e.kind {
            ExprKind::Path(QPath::Resolved(_, p)) => match p.res {
                Res::Local(id) => Some(id),
                _ => None,
            },
            ExprKind::DropTemps(x) => self.local(x),
            _ => None,
        }
    }

    /// The function a call runs, through the trait where the type is known.
    fn callee(&self, e: &Expr<'tcx>) -> Option<DefId> {
        let (id, node) = match e.kind {
            ExprKind::MethodCall(..) => (self.tr.type_dependent_def_id(e.hir_id)?, e.hir_id),
            ExprKind::Call(f, _) => {
                let ExprKind::Path(ref q) = f.kind else { return None };
                match self.tr.qpath_res(q, f.hir_id) {
                    Res::Def(DefKind::Fn | DefKind::AssocFn | DefKind::Ctor(..), id) => (id, f.hir_id),
                    _ => return None,
                }
            }
            _ => return None,
        };
        if self.tcx.trait_of_assoc(id).is_some() {
            let args = self.tcx.erase_and_anonymize_regions(self.tr.node_args(node));
            if args.len() == self.tcx.generics_of(id).count()
                && let Ok(Some(i)) = ty::Instance::try_resolve(self.tcx, self.env, id, args)
            {
                return Some(i.def_id());
            }
        }
        Some(id)
    }

    /// Our own summary of a function, if it is one of ours.
    fn known(&self, id: DefId) -> Option<Facts> {
        self.book.fns.get(&key(self.tcx, id)).copied()
    }

    fn args_of(&self, e: &'tcx Expr<'tcx>) -> Vec<&'tcx Expr<'tcx>> {
        match e.kind {
            ExprKind::MethodCall(_, r, a, _) => std::iter::once(r).chain(a.iter()).collect(),
            ExprKind::Call(_, a) => a.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// The order an argument is read in: a whole map handed over to be
    /// walked is in random order.
    fn arg_order(&self, id: Option<DefId>, i: usize, e: &'tcx Expr<'tcx>) -> Order {
        let mut o = self.order_of(e);
        if self.is_table(self.ty(e)) {
            let walked = id.is_none_or(|id| {
                let sig = self.tcx.fn_sig(id).instantiate_identity().skip_normalization().skip_binder();
                sig.inputs().get(i).is_some_and(|t| matches!(t.peel_refs().kind(), ty::Param(_) | ty::Alias(..)))
            });
            if walked {
                o.own |= HASH;
            }
        }
        o
    }

    /// The order the value of `e` is in.
    fn order_of(&self, e: &'tcx Expr<'tcx>) -> Order {
        let t = self.ty(e);
        let mut o = self.order_in(e);
        if self.random_ty(t) {
            o.own |= HASH;
        } else if !self.listy(t) {
            o.own = 0;
        }
        o
    }

    fn order_in(&self, e: &'tcx Expr<'tcx>) -> Order {
        match e.kind {
            ExprKind::Path(_) => self.local(e).and_then(|l| self.order.get(&l).copied()).unwrap_or_default(),
            ExprKind::AddrOf(_, _, x)
            | ExprKind::Unary(UnOp::Deref, x)
            | ExprKind::DropTemps(x)
            | ExprKind::Cast(x, _)
            | ExprKind::Type(x, _)
            | ExprKind::Use(x, _) => self.order_of(x),
            ExprKind::Field(x, _) => {
                let mut o = self.order_of(x).element();
                // A struct's field is known by itself, not by its neighbours.
                if let Some(k) = self.field_key(e) {
                    let random = self.book.random_fields.contains(&k) && !self.book.sorted_fields.contains(&k);
                    o.own = if random { HASH } else { 0 };
                }
                o
            }
            // `v[..10]` is still the list, in its own order.
            ExprKind::Index(x, i, _) => {
                let o = self.order_of(x);
                if self.adt(self.ty(i)).is_some_and(|p| p.contains("::ops::range::")) { o } else { o.element() }
            }
            ExprKind::If(_, a, b) => self.order_of(a).or(b.map(|b| self.order_of(b)).unwrap_or_default()),
            ExprKind::Match(_, arms, _) => arms.iter().fold(Order::default(), |o, a| o.or(self.order_of(a.body))),
            ExprKind::Block(b, _) => b.expr.map(|x| self.order_of(x)).unwrap_or_default(),
            ExprKind::Tup(xs) | ExprKind::Array(xs) => {
                xs.iter().fold(Order::default(), |o, x| o.or(self.order_of(x).inside()))
            }
            ExprKind::Struct(_, fs, _) => fs.iter().fold(Order::default(), |o, f| o.or(self.order_of(f.expr).inside())),
            ExprKind::Call(..) | ExprKind::MethodCall(..) => self.call_order(e),
            _ => Order::default(),
        }
    }

    fn call_order(&self, e: &'tcx Expr<'tcx>) -> Order {
        let id = self.callee(e);
        let args = self.args_of(e);
        if let Some(f) = id.and_then(|id| self.known(id)) {
            let through = |m: u64| {
                let mut o = m & REAL;
                for (i, a) in args.iter().enumerate() {
                    if m & param_bit(i) != 0 {
                        o |= self.arg_order(id, i, a).own;
                    }
                }
                o
            };
            return Order { own: through(f.ret.own), inner: through(f.ret.inner) };
        }
        if id.is_some_and(|id| id.is_local()) {
            return Order::default();
        }
        let ExprKind::MethodCall(seg, recv, rest, _) = e.kind else {
            // `Some(x)`, `Box::new(x)`, `Vec::from_iter(x)`, `mem::take(x)`.
            return args.iter().enumerate().fold(Order::default(), |o, (i, a)| o.or(self.arg_order(id, i, a)));
        };
        let name = seg.ident.as_str();
        if name.starts_with("sort") || name.starts_with("k_smallest") {
            return Order::default();
        }
        let r = self.order_of(recv);
        let mut o = if ELEMENT.contains(&name) && !self.wrapper(self.ty(recv)) { r.element() } else { r };
        for (i, a) in rest.iter().enumerate() {
            if let ExprKind::Closure(c) = a.kind {
                let b = self.order_of(self.tcx.hir_body(c.body).value);
                o = match name {
                    "map" | "filter_map" | "map_while" if !self.wrapper(self.ty(recv)) => {
                        Order { own: o.own, inner: b.own | b.inner }
                    }
                    "flat_map" => Order { own: o.own | b.own, inner: b.inner },
                    "map" | "and_then" | "unwrap_or_else" | "map_or" | "map_or_else" | "or_else" => o.or(b),
                    _ => o,
                };
            } else if matches!(name, "zip" | "chain" | "interleave" | "unwrap_or" | "map_or" | "or") {
                o = o.or(self.arg_order(None, i, a));
            }
        }
        o
    }

    /// An `Option` or the like: its methods hand on the one thing inside.
    fn wrapper(&self, t: Ty<'tcx>) -> bool {
        self.adt(t).is_some_and(|p| {
            std_crate(&p)
                && ["Option", "Result", "Mutex", "RwLock", "RefCell", "MutexGuard", "RefMut", "Ref", "Entry"]
                    .contains(&p.rsplit("::").next().unwrap_or(""))
        })
    }

    fn field_key(&self, e: &'tcx Expr<'tcx>) -> Option<String> {
        let ExprKind::Field(x, _) = e.kind else { return None };
        let t = self.tr.expr_ty_adjusted_opt(x)?.peel_refs();
        let ty::Adt(d, _) = t.kind() else { return None };
        if !d.is_struct() {
            return None;
        }
        let i = self.tr.opt_field_index(e.hir_id)?;
        Some(key(self.tcx, d.non_enum_variant().fields[i].did))
    }

    /// The keys an index is made of, when it is made of nothing else.
    fn keys_in(&self, e: &'tcx Expr<'tcx>) -> HashSet<HirId> {
        match e.kind {
            ExprKind::Path(_) => match self.local(e) {
                Some(l) => match self.key_of.get(&l) {
                    Some(k) => k.clone(),
                    None => HashSet::from([l]),
                },
                None => HashSet::new(),
            },
            ExprKind::AddrOf(_, _, x)
            | ExprKind::Unary(UnOp::Deref, x)
            | ExprKind::DropTemps(x)
            | ExprKind::Cast(x, _) => self.keys_in(x),
            ExprKind::Tup(xs) => xs.iter().flat_map(|x| self.keys_in(x)).collect(),
            // The number inside `Id(u32)`.
            ExprKind::Field(x, _) if matches!(self.ty(x).peel_refs().kind(), ty::Adt(d, _) if d.is_struct() && d.all_fields().count() == 1) => {
                self.keys_in(x)
            }
            ExprKind::MethodCall(s, x, [], _)
                if matches!(
                    s.ident.as_str(),
                    "index" | "clone" | "to_owned" | "to_string" | "as_str" | "into" | "copied"
                ) =>
            {
                self.keys_in(x)
            }
            _ => HashSet::new(),
        }
    }

    fn place(&self, e: &'tcx Expr<'tcx>) -> Place {
        match e.kind {
            ExprKind::Path(ref q) => match self.local(e) {
                Some(l) => match self.alias.get(&l) {
                    Some(p) => p.clone(),
                    None => Place { root: Some(l), bare: true, ..Place::default() },
                },
                None => Place {
                    global: matches!(self.tr.qpath_res(q, e.hir_id), Res::Def(DefKind::Static { .. }, _)),
                    ..Place::default()
                },
            },
            ExprKind::AddrOf(_, _, x) | ExprKind::Unary(UnOp::Deref, x) | ExprKind::DropTemps(x) => self.place(x),
            ExprKind::Field(x, _) => Place { bare: false, ..self.place(x) },
            ExprKind::Index(x, i, _) => {
                let mut p = self.place(x);
                p.bare = false;
                p.keys.extend(self.keys_in(i));
                p
            }
            ExprKind::MethodCall(_, x, args, _) => {
                let mut p = self.place(x);
                p.bare = false;
                for a in args {
                    p.keys.extend(self.keys_in(a));
                }
                p
            }
            // `Some(x)?` and the like.
            ExprKind::Match(x, _, MatchSource::TryDesugar(_)) => self.place(x),
            ExprKind::Call(_, [x, ..]) if self.ty(e).is_mutable_ptr() || self.wrapper(self.ty(e)) => {
                Place { bare: false, ..self.place(x) }
            }
            _ => Place::default(),
        }
    }

    /// Whether adding this value comes out the same in any order: a whole
    /// number or a short binary fraction, far below 2^53.
    fn whole(&self, e: &'tcx Expr<'tcx>) -> bool {
        match e.kind {
            ExprKind::Lit(l) => match l.node {
                LitKind::Int(..) => true,
                LitKind::Float(s, _) => {
                    s.as_str().replace('_', "").parse::<f64>().is_ok_and(|v| (v * 1024.0).fract() == 0.0)
                }
                _ => false,
            },
            ExprKind::Cast(x, _) => {
                let t = self.ty(x);
                t.is_integral() || t.is_bool() || self.whole(x)
            }
            ExprKind::Path(_) => {
                self.local(e).is_some_and(|l| self.exact.contains(&l)) || self.ty(e).peel_refs().is_integral()
            }
            ExprKind::AddrOf(_, _, x) | ExprKind::Unary(_, x) | ExprKind::DropTemps(x) => self.whole(x),
            ExprKind::Binary(op, a, b) => {
                matches!(op.node, BinOpKind::Add | BinOpKind::Sub | BinOpKind::Mul) && self.whole(a) && self.whole(b)
            }
            ExprKind::If(_, a, Some(b)) => self.whole(a) && self.whole(b),
            ExprKind::Match(_, arms, _) => arms.iter().all(|a| self.whole(a.body)),
            ExprKind::Block(b, _) => b.expr.is_some_and(|x| self.whole(x)),
            ExprKind::Tup(xs) => xs.iter().all(|x| self.whole(x)),
            ExprKind::MethodCall(s, x, a, _) => match s.ident.as_str() {
                "floor" | "round" | "ceil" | "trunc" => true,
                "max" | "min" => self.whole(x) && a.iter().all(|a| self.whole(a)),
                _ => self.ty(e).is_integral(),
            },
            ExprKind::Call(f, a) => {
                let from = matches!(f.kind, ExprKind::Path(QPath::TypeRelative(_, s)) if s.ident.as_str() == "from");
                let some = matches!(f.kind, ExprKind::Path(QPath::Resolved(_, p)) if p.segments.last().is_some_and(|s| s.ident.as_str() == "Some"));
                (from || some) && a.iter().all(|a| self.whole(a)) || self.ty(e).is_integral()
            }
            ExprKind::Field(..) | ExprKind::Index(..) => self.ty(e).is_integral(),
            _ => false,
        }
    }

    /// Whether every item of a walk is `whole`.
    fn whole_items(&self, e: &'tcx Expr<'tcx>) -> bool {
        let ExprKind::MethodCall(s, r, a, _) = e.kind else { return false };
        match (s.ident.as_str(), a) {
            ("map" | "filter_map", [c]) => match c.kind {
                ExprKind::Closure(c) => {
                    let v = self.tcx.hir_body(c.body).value;
                    self.whole(v) || self.whole_option(v)
                }
                _ => false,
            },
            ("filter" | "copied" | "cloned" | "take" | "skip" | "rev" | "take_while" | "skip_while" | "inspect", _) => {
                self.whole_items(r)
            }
            _ => false,
        }
    }

    /// `cond.then_some(1.0)` and `cond.then(|| 1.0)`.
    fn whole_option(&self, e: &'tcx Expr<'tcx>) -> bool {
        match e.kind {
            ExprKind::MethodCall(s, _, [a], _) if s.ident.as_str() == "then_some" => self.whole(a),
            ExprKind::MethodCall(s, _, [a], _) if s.ident.as_str() == "then" => match a.kind {
                ExprKind::Closure(c) => self.whole(self.tcx.hir_body(c.body).value),
                _ => false,
            },
            _ => false,
        }
    }

    fn report(&mut self, order: u64, span: Span, what: String) {
        self.facts.sums |= order & !REAL;
        if order & REAL != 0 {
            let why = if order & THREADS != 0 { "in the order threads finish" } else { "in a hash map's random order" };
            self.found.push(Finding { span: span.source_callsite(), kind: "sum", what: format!("{what} {why}") });
        }
    }

    /// Decimals added to `p` here: random if a random walk goes round it.
    fn add_to(&mut self, p: &Place, span: Span, what: &str) {
        let depth = match p.root {
            Some(r) => self.depth.get(&r).copied().unwrap_or(0),
            None if p.global => 0,
            None => return,
        };
        let mut order = 0;
        for f in self.frames.iter().skip(depth) {
            if f.order != 0 && (f.keys.is_empty() || !f.keys.is_subset(&p.keys)) {
                order |= f.order;
            }
        }
        if let Some(r) = p.root
            && let Some(&i) = self.params.get(&r)
            && self.local_ty(r).is_mutable_ptr()
        {
            self.facts.adds_to |= param_bit(i);
        }
        if order != 0 {
            self.report(order, span, what.into());
        }
    }

    fn bindings(p: &'tcx Pat<'tcx>) -> Vec<HirId> {
        let mut v = Vec::new();
        p.each_binding(|_, id, _, _| v.push(id));
        v
    }

    /// Whether the pattern names every part, so its names hold it all.
    fn names_all(p: &'tcx Pat<'tcx>) -> bool {
        let mut all = true;
        p.walk_always(|q| all &= !matches!(q.kind, PatKind::Wild));
        if let PatKind::Tuple(_, d) = p.kind {
            all &= d.as_opt_usize().is_none();
        }
        all
    }

    fn bind(&mut self, p: &'tcx Pat<'tcx>, o: Order) {
        match p.kind {
            PatKind::Binding(_, id, _, sub) => {
                self.depth.insert(id, self.frames.len());
                let t = self.local_ty(id);
                let mut o = o;
                if !self.listy(t) {
                    o.own = 0;
                }
                self.order.insert(id, o);
                if let Some(s) = sub {
                    self.bind(s, o);
                }
            }
            PatKind::Ref(q, ..) | PatKind::Deref(q) | PatKind::Guard(q, _) => self.bind(q, o),
            PatKind::Tuple(ps, _) => ps.iter().for_each(|q| self.bind(q, o.element())),
            PatKind::TupleStruct(_, ps, _) => {
                let same = self.wrapper(self.local_ty(p.hir_id))
                    || self.adt(self.local_ty(p.hir_id)).is_some_and(|p| p.ends_with("::ControlFlow"));
                let o = if same { o } else { o.element() };
                ps.iter().for_each(|q| self.bind(q, o));
            }
            PatKind::Struct(_, fs, _) => fs.iter().for_each(|f| self.bind(f.pat, o.element())),
            PatKind::Or(ps) => ps.iter().for_each(|q| self.bind(q, o)),
            PatKind::Slice(a, m, b) => {
                a.iter().chain(b).for_each(|q| self.bind(q, o.element()));
                m.iter().for_each(|q| self.bind(q, o));
            }
            _ => {}
        }
    }

    /// `&mut` names in `p` point into the place `init` comes from.
    fn point(&mut self, p: &'tcx Pat<'tcx>, init: &'tcx Expr<'tcx>) {
        let place = self.place(init);
        if place.root.is_none() && !place.global {
            return;
        }
        for id in Self::bindings(p) {
            let t = self.local_ty(id);
            let guard = self
                .adt(t)
                .is_some_and(|p| p.ends_with("MutexGuard") || p.ends_with("::RefMut") || p.ends_with("WriteGuard"));
            if (t.is_mutable_ptr() || guard) && place.root != Some(id) {
                self.alias.insert(id, Place { bare: place.bare && t.is_mutable_ptr(), ..place.clone() });
            }
        }
    }

    fn come_from(&mut self, p: &'tcx Pat<'tcx>, e: &'tcx Expr<'tcx>) {
        if let Some(r) = self.place(e).root {
            for id in Self::bindings(p) {
                self.from.insert(id, r);
            }
        }
    }

    /// The names bound to the map's key, when `t` hands out whole keys.
    fn key_names(&self, t: Ty<'tcx>, p: &'tcx Pat<'tcx>) -> HashSet<HirId> {
        let mut t = t.peel_refs();
        loop {
            let ty::Adt(d, args) = t.kind() else { return HashSet::new() };
            let path = self.path(d.did());
            let last = path.rsplit("::").next().unwrap_or("");
            if random_iter(&path) {
                let whole = path.contains("::set::") || last.contains("Keys");
                let mut p = p;
                while let PatKind::Ref(q, ..) = p.kind {
                    p = q;
                }
                let part = match p.kind {
                    _ if whole => p,
                    PatKind::Tuple([k, _], _) if !last.contains("Values") => k,
                    _ => return HashSet::new(),
                };
                return if Self::names_all(part) { Self::bindings(part).into_iter().collect() } else { HashSet::new() };
            }
            if !matches!(
                last,
                "Filter" | "Copied" | "Cloned" | "Peekable" | "Skip" | "Take" | "TakeWhile" | "SkipWhile" | "Inspect"
            ) {
                return HashSet::new();
            }
            match args.types().next() {
                Some(u) => t = u,
                None => return HashSet::new(),
            }
        }
    }

    /// A closure's body.
    fn closure(&mut self, e: &'tcx Expr<'tcx>) {
        let base = std::mem::replace(&mut self.base, self.frames.len());
        self.visit(e);
        self.base = base;
    }

    fn visit_all(&mut self, es: &'tcx [Expr<'tcx>]) {
        for e in es {
            self.visit(e);
        }
    }

    fn block(&mut self, b: &'tcx hir::Block<'tcx>) {
        let tests = self.tests.len();
        for s in b.stmts {
            match s.kind {
                StmtKind::Let(l) => {
                    if let Some(x) = l.init {
                        self.visit(x);
                        self.let_(l.pat, x);
                    } else {
                        self.bind(l.pat, Order::default());
                    }
                    if let Some(b) = l.els {
                        self.block(b);
                    }
                }
                StmtKind::Expr(x) | StmtKind::Semi(x) => {
                    self.visit(x);
                    // `if c { continue; }`: what follows runs when `c` isn't so.
                    if let ExprKind::If(c, a, None) = x.kind
                        && self.ty(a).is_never()
                    {
                        self.tests.push((c, self.frames.len(), false));
                    }
                }
                StmtKind::Item(_) => {}
            }
        }
        if let Some(x) = b.expr {
            self.visit(x);
        }
        self.tests.truncate(tests);
    }

    fn let_(&mut self, p: &'tcx Pat<'tcx>, x: &'tcx Expr<'tcx>) {
        let o = self.order_of(x);
        self.bind(p, o);
        self.point(p, x);
        let v = self.val(x);
        self.name(p, v);
        self.shape_let(p, x, o);
        if let PatKind::Binding(m, id, _, None) = p.kind {
            if self.whole(x) && m.1.is_not() {
                self.exact.insert(id);
            }
            let k = self.keys_in(x);
            if !k.is_empty() && m.1.is_not() && self.local(x).is_none() {
                self.key_of.insert(id, k);
            }
        }
    }

    /// The parts of a `for` loop.
    fn for_loop(
        e: &'tcx Expr<'tcx>,
    ) -> Option<(&'tcx Pat<'tcx>, &'tcx Expr<'tcx>, &'tcx Expr<'tcx>, &'tcx Expr<'tcx>)> {
        let ExprKind::Match(it, [arm], MatchSource::ForLoopDesugar) = e.kind else { return None };
        let ExprKind::Call(_, [arg]) = it.kind else { return None };
        let ExprKind::Loop(b, ..) = arm.body.kind else { return None };
        let inner = match (b.stmts, b.expr) {
            ([s], _) => match s.kind {
                StmtKind::Expr(x) | StmtKind::Semi(x) => x,
                _ => return None,
            },
            (_, Some(x)) => x,
            _ => return None,
        };
        let ExprKind::Match(_, [_, some], _) = inner.kind else { return None };
        let pat = match some.pat.kind {
            PatKind::Struct(_, [f], _) => f.pat,
            PatKind::TupleStruct(_, [p], _) => p,
            _ => return None,
        };
        Some((pat, it, arg, some.body))
    }

    fn visit(&mut self, e: &'tcx Expr<'tcx>) {
        if let Some((pat, it, arg, body)) = Self::for_loop(e) {
            self.visit(arg);
            let mut o = self.order_of(arg);
            if self.random_ty(self.ty(it)) {
                o.own |= HASH;
            }
            let keys = self.key_names(self.ty(it), pat);
            self.item(pat, arg);
            self.frames.push(Frame { order: o.own, keys, item: Some(pat.hir_id) });
            self.bind(pat, o.element());
            self.come_from(pat, arg);
            if o.own & REAL == 0 {
                self.point(pat, arg);
            }
            self.visit(body);
            self.frames.pop();
            return;
        }
        match e.kind {
            ExprKind::MethodCall(..) | ExprKind::Call(..) => self.call(e),
            ExprKind::AssignOp(op, l, r) => {
                self.visit(r);
                self.visit(l);
                let adds = matches!(
                    op.node,
                    hir::AssignOpKind::AddAssign
                        | hir::AssignOpKind::SubAssign
                        | hir::AssignOpKind::MulAssign
                        | hir::AssignOpKind::DivAssign
                );
                if adds && self.decimal(self.ty(l)) && !self.whole(r) {
                    let p = self.place(l);
                    self.add_to(&p, e.span, "decimals added up");
                }
            }
            ExprKind::Assign(l, r, _) => {
                self.visit(r);
                self.visit(l);
                if self.decimal(self.ty(l)) && self.adds_itself(l, r) {
                    let p = self.place(l);
                    self.add_to(&p, e.span, "decimals added up");
                }
                self.kept(l, r, e.span);
                let o = self.order_of(r);
                if let Some(id) = self.local(l) {
                    self.order.insert(id, o);
                    self.shapes.remove(&id);
                    if (o.own | o.inner) & REAL != 0 {
                        let s = self.shape_of(r);
                        self.shapes.insert(id, s);
                    }
                } else {
                    self.keep(l, o.inside().inner);
                    if o.own & REAL != 0
                        && let Some(k) = self.field_key(l)
                    {
                        self.random_fields.insert(k);
                    }
                }
            }
            ExprKind::Binary(op, a, b) => {
                self.visit(a);
                self.visit(b);
                if matches!(op.node, BinOpKind::Add | BinOpKind::Sub | BinOpKind::Mul | BinOpKind::Div)
                    && self.decimal(self.ty(e))
                {
                    for (x, y) in [(a, b), (b, a)] {
                        let Some(f) = self.place(x).root.and_then(|r| self.running.get(&r).copied()) else { continue };
                        if !self.whole(y) {
                            let order = self.frames[f].order;
                            if order != 0 {
                                self.report(order, e.span, "decimals added up".into());
                            }
                        }
                        break;
                    }
                }
            }
            ExprKind::Match(x, arms, _) => {
                self.visit(x);
                let o = self.order_of(x);
                let v = self.val(x);
                for a in arms {
                    self.bind(a.pat, o);
                    self.point(a.pat, x);
                    self.name(a.pat, v.clone());
                    let n = self.tests.len();
                    if let Some(g) = a.guard {
                        self.visit(g);
                        self.tests.push((g, self.frames.len(), true));
                    }
                    self.visit(a.body);
                    self.tests.truncate(n);
                }
            }
            ExprKind::Let(l) => {
                self.visit(l.init);
                self.let_(l.pat, l.init);
            }
            ExprKind::If(c, a, b) => {
                self.visit(c);
                self.tests.push((c, self.frames.len(), true));
                self.visit(a);
                self.tests.pop();
                if let Some(b) = b {
                    self.tests.push((c, self.frames.len(), false));
                    self.visit(b);
                    self.tests.pop();
                }
            }
            ExprKind::Loop(b, ..) | ExprKind::Block(b, _) => self.block(b),
            ExprKind::Closure(c) => {
                let b = self.tcx.hir_body(c.body);
                for p in b.params {
                    self.bind(p.pat, Order::default());
                }
                self.closure(b.value);
            }
            ExprKind::Struct(_, fs, tail) => {
                let v = match self.ty(e).kind() {
                    ty::Adt(d, _) if d.is_struct() => Some(d.non_enum_variant()),
                    _ => None,
                };
                for f in fs {
                    self.visit(f.expr);
                    if self.order_of(f.expr).own & REAL != 0
                        && let Some(v) = v
                        && let Some(i) = self.tr.opt_field_index(f.hir_id)
                    {
                        self.random_fields.insert(key(self.tcx, v.fields[i].did));
                    }
                }
                if let hir::StructTailExpr::Base(x) = tail {
                    self.visit(x);
                }
            }
            ExprKind::Ret(x) => {
                if let Some(x) = x {
                    self.visit(x);
                    // `x?` hands back only that there is nothing, or an error.
                    if !matches!(x.kind, ExprKind::Call(..)) || !e.span.from_expansion() {
                        self.handed(x, e.span);
                    }
                    self.facts.ret = self.facts.ret.or(self.order_of(x));
                }
            }
            ExprKind::Break(_, x) => {
                if let Some(x) = x {
                    self.visit(x);
                }
            }
            ExprKind::Array(xs) | ExprKind::Tup(xs) => self.visit_all(xs),
            ExprKind::Index(a, b, _) => {
                self.visit(a);
                self.visit(b);
            }
            ExprKind::Unary(_, x)
            | ExprKind::Cast(x, _)
            | ExprKind::Type(x, _)
            | ExprKind::DropTemps(x)
            | ExprKind::Field(x, _)
            | ExprKind::AddrOf(_, _, x)
            | ExprKind::Use(x, _)
            | ExprKind::Repeat(x, _)
            | ExprKind::Yield(x, _)
            | ExprKind::Become(x)
            | ExprKind::UnsafeBinderCast(_, x, _) => self.visit(x),
            _ => {}
        }
    }

    /// `x = x + v`, `x = (x + v).min(1.0)`.
    fn adds_itself(&self, l: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>) -> bool {
        let sm = self.tcx.sess.source_map();
        let Ok(name) = sm.span_to_snippet(l.span) else { return false };
        let same = |x: &Expr<'tcx>| sm.span_to_snippet(x.span).is_ok_and(|s| s == name);
        match r.kind {
            ExprKind::Binary(op, a, b) if !op.node.is_comparison() => {
                (same(a) && !self.whole(b))
                    || (same(b) && !self.whole(a))
                    || self.adds_itself(l, a)
                    || self.adds_itself(l, b)
            }
            ExprKind::MethodCall(_, x, _, _) | ExprKind::DropTemps(x) => self.adds_itself(l, x),
            _ => false,
        }
    }

    /// Something in random order `inner` is kept inside the place `e`.
    fn keep(&mut self, e: &'tcx Expr<'tcx>, inner: u64) {
        if inner != 0
            && let Some(r) = self.place(e).root
        {
            self.order.entry(r).or_default().inner |= inner;
        }
    }

    /// The list `e` is filled in the order `order`.
    fn fill(&mut self, e: &'tcx Expr<'tcx>, order: u64) {
        if order == 0 {
            return;
        }
        let p = self.place(e);
        let Some(r) = p.root else { return };
        let o = self.order.entry(r).or_default();
        if p.bare {
            o.own |= order;
        } else {
            o.inner |= order;
            let mut x = e;
            while let ExprKind::AddrOf(_, _, y) | ExprKind::Unary(UnOp::Deref, y) = x.kind {
                x = y;
            }
            if order & REAL != 0
                && let Some(k) = self.field_key(x)
            {
                self.random_fields.insert(k);
            }
        }
    }

    fn call(&mut self, e: &'tcx Expr<'tcx>) {
        let id = self.callee(e);
        let args = self.args_of(e);
        let known = id.and_then(|id| self.known(id));
        let path = id.map(|id| self.path(id)).unwrap_or_default();
        let ours = known.is_some() || id.is_some_and(|id| id.is_local());
        let threads = path.starts_with("rayon");
        let name = match e.kind {
            ExprKind::MethodCall(s, ..) => s.ident.as_str().to_string(),
            _ => String::new(),
        };
        if let ExprKind::Call(f, _) = e.kind {
            self.visit(f);
        }
        // A closure is read after the walk it is given to.
        for a in &args {
            if !matches!(a.kind, ExprKind::Closure(_)) {
                self.visit(a);
            }
        }
        let recv = match e.kind {
            ExprKind::MethodCall(_, r, ..) => Some(r),
            _ => None,
        };
        let mut walk = recv.filter(|_| !ours).map(|r| self.order_of(r)).unwrap_or_default();
        let wrapped = recv.is_some_and(|r| self.wrapper(self.ty(r)));
        if let Some(r) = recv
            && self.is_table(self.ty(r))
            && matches!(name.as_str(), "retain" | "extract_if")
        {
            walk.own |= HASH;
        }
        if threads && recv.is_some() {
            walk.own |= THREADS;
        }
        for a in &args {
            let ExprKind::Closure(c) = a.kind else { continue };
            let b = self.tcx.hir_body(c.body);
            if ours || recv.is_none() || wrapped {
                for p in b.params {
                    self.bind(p.pat, if wrapped { walk } else { Order::default() });
                    if let (Some(r), true) = (recv, wrapped) {
                        self.point(p.pat, r);
                        let v = self.val(r);
                        self.name(p.pat, v);
                    }
                }
                self.closure(b.value);
                continue;
            }
            let r = recv.unwrap();
            // The running value of a fold is not an item of the walk.
            let run = match (name.as_str(), b.params.len()) {
                ("fold" | "try_fold" | "rfold" | "scan" | "reduce" | "try_reduce" | "fold_with" | "tree_reduce", 2) => {
                    1
                }
                _ => 0,
            };
            let at = self.frames.len();
            for p in &b.params[..run] {
                self.bind(p.pat, Order::default());
                for id in Self::bindings(p.pat) {
                    self.running.insert(id, at);
                }
            }
            let keys = match &b.params[run..] {
                [p] => self.key_names(self.ty(r), p.pat),
                [k, _] if name == "retain" && Self::names_all(k.pat) => Self::bindings(k.pat).into_iter().collect(),
                _ => HashSet::new(),
            };
            for p in &b.params[run..] {
                self.item(p.pat, r);
            }
            let item = b.params.get(run).map(|p| p.pat.hir_id);
            self.frames.push(Frame { order: walk.own, keys, item });
            for p in &b.params[run..] {
                self.bind(p.pat, walk.element());
                self.come_from(p.pat, r);
                if walk.own & REAL == 0 {
                    self.point(p.pat, r);
                }
            }
            self.closure(b.value);
            self.frames.pop();
        }
        if let Some(f) = known {
            for (i, a) in args.iter().enumerate() {
                if f.sums & param_bit(i) != 0 {
                    let o = self.arg_order(id, i, a).own;
                    if o != 0 {
                        self.report(
                            o,
                            e.span,
                            format!("a list handed to `{}`, which adds its decimals up,", self.short(id)),
                        );
                    }
                }
                if f.ties & param_bit(i) != 0 {
                    let o = self.arg_order(id, i, a).own & !THREADS;
                    if o != 0 {
                        let what = format!(
                            "`{}` lets the order of its list, a hash map's random one, settle a tie",
                            self.short(id)
                        );
                        self.tie(o, e.span, what);
                    }
                }
                if f.adds_to & param_bit(i) != 0 {
                    let p = self.place(a);
                    self.add_to(&p, e.span, &format!("decimals added up by `{}`", self.short(id)));
                }
                if f.sorts & param_bit(i) != 0 {
                    self.sorted(a);
                }
            }
            for a in &args {
                if self.is_dice(a) {
                    self.dice(e, a);
                }
            }
            return;
        }
        for a in &args {
            if self.is_dice(a) {
                self.dice(e, a);
            }
        }
        let Some(r) = recv else { return };
        let ExprKind::MethodCall(_, _, rest, _) = e.kind else { return };
        self.picks(e, &name, r, rest, walk.own);
        if name == "insert"
            && let [k, v] = rest
            && !self.listy(self.ty(r))
        {
            self.overwrites(e, r, k, v);
        }
        if let ("or_insert" | "or_insert_with", [v]) = (name.as_str(), rest) {
            self.first_in(e, r, v);
        }
        match name.as_str() {
            "sum" | "product" | "sum1" | "product1" => {
                if walk.own != 0 && self.decimal(self.ty(e)) && !self.whole_items(r) {
                    self.report(walk.own, e.span, "decimals added up".into());
                }
            }
            "fold" | "reduce" | "try_fold" => {
                // `fold(0.0, Add::add)`, `reduce(f64::add)`.
                for a in &args[1..] {
                    if let ExprKind::Path(ref q) = a.kind
                        && let Res::Def(_, d) = self.tr.qpath_res(q, a.hir_id)
                        && matches!(self.tcx.opt_item_name(d).as_ref().map(|s| s.as_str()), Some("add" | "mul"))
                        && walk.own != 0
                        && self.decimal(self.ty(e))
                    {
                        self.report(walk.own, e.span, "decimals added up".into());
                    }
                }
            }
            "add_assign" | "sub_assign" | "mul_assign" => {
                if self.decimal(self.ty(r)) && !args[1..].iter().all(|a| self.whole(a)) {
                    let p = self.place(r);
                    self.add_to(&p, e.span, "decimals added up");
                }
            }
            "push" | "push_back" | "push_front" | "insert" | "extend" | "append" | "extend_from_slice" => {
                let last = args[args.len() - 1];
                let o = self.arg_order(None, 0, last);
                let list = self.listy(self.ty(r));
                if list {
                    let p = self.place(r);
                    let depth = p.root.and_then(|r| self.depth.get(&r).copied()).unwrap_or(0);
                    let mut order = 0;
                    for f in self.frames.iter().skip(depth) {
                        if f.keys.is_empty() || !f.keys.is_subset(&p.keys) {
                            order |= f.order;
                        }
                    }
                    if matches!(name.as_str(), "extend" | "append" | "extend_from_slice") {
                        order |= o.own;
                        self.keep(r, o.inner);
                    } else {
                        self.keep(r, o.own | o.inner);
                    }
                    if order & REAL != 0 {
                        self.put(r, last, matches!(name.as_str(), "extend" | "append" | "extend_from_slice"));
                    }
                    self.fill(r, order);
                } else {
                    self.keep(r, if name == "extend" { o.inner } else { o.own | o.inner });
                }
            }
            n if n.starts_with("sort") || n.starts_with("par_sort") => {
                self.sorted(r);
            }
            _ => {}
        }
    }

    /// The list `e` is sorted here: its order is its own from now on.
    fn sorted(&mut self, e: &'tcx Expr<'tcx>) {
        let p = self.place(e);
        let mut x = e;
        while let ExprKind::AddrOf(_, _, y) | ExprKind::Unary(UnOp::Deref, y) = x.kind {
            x = y;
        }
        if let Some(k) = self.field_key(x) {
            self.sorted_fields.insert(k);
        }
        let Some(root) = p.root else { return };
        let o = self.order.entry(root).or_default();
        if p.bare {
            o.own = 0;
            if let Some(&i) = self.params.get(&root) {
                self.facts.sorts |= param_bit(i);
            }
        } else {
            o.inner = 0;
        }
        if let Some(l) = self.local(x) {
            self.order.entry(l).or_default().own = 0;
        }
        if let Some(f) = self.from.get(&root) {
            self.order.entry(*f).or_default().inner = 0;
        }
    }

    fn short(&self, id: Option<DefId>) -> String {
        id.map(|i| self.path(i).rsplit("::").next().unwrap_or("").to_string()).unwrap_or_default()
    }
}

/// `// order-ok: why` on the line above a finding or on its own lines.
fn excused(tcx: TyCtxt<'_>, span: Span) -> bool {
    let sm = tcx.sess.source_map();
    let (lo, hi) = (sm.lookup_char_pos(span.lo()), sm.lookup_char_pos(span.hi()));
    (lo.line.saturating_sub(1).max(1)..=hi.line).any(|n| {
        lo.file
            .get_line(n - 1)
            .is_some_and(|l| l.split_once("// order-ok:").is_some_and(|(_, why)| !why.trim().is_empty()))
    })
}

fn check(tcx: TyCtxt<'_>) {
    let dir = std::env::var_os("ORDER_CHECK_FACTS").map(PathBuf::from);
    let mut book = Book::default();
    if let Some(d) = &dir {
        for c in tcx.crates(()) {
            if let Ok(t) = std::fs::read_to_string(d.join(format!("{:?}", tcx.stable_crate_id(*c)))) {
                book.read(&t);
            }
        }
    }
    let names = Names::default();
    let owners: Vec<_> = tcx.hir_body_owners().filter(|o| !tcx.is_typeck_child(o.to_def_id())).collect();
    let mut found = Vec::new();
    // Summaries feed summaries, so go round until none changes.
    for _ in 0..12 {
        found.clear();
        let mut next = book.clone();
        for &o in &owners {
            let body = tcx.hir_body_owned_by(o);
            let mut w = Walk {
                tcx,
                tr: tcx.typeck(o),
                env: TypingEnv::post_analysis(tcx, o),
                book: &book,
                names: &names,
                order: HashMap::new(),
                depth: HashMap::new(),
                alias: HashMap::new(),
                from: HashMap::new(),
                key_of: HashMap::new(),
                exact: HashSet::new(),
                params: HashMap::new(),
                running: HashMap::new(),
                frames: Vec::new(),
                vals: HashMap::new(),
                shapes: HashMap::new(),
                marks: HashMap::new(),
                tests: Vec::new(),
                base: 0,
                facts: Facts::default(),
                random_fields: BTreeSet::new(),
                sorted_fields: BTreeSet::new(),
                found: Vec::new(),
            };
            for (i, p) in body.params.iter().enumerate() {
                w.bind(p.pat, Order { own: param_bit(i), inner: 0 });
                if let PatKind::Binding(_, id, ..) = p.pat.kind {
                    w.params.insert(id, i);
                }
            }
            w.visit(body.value);
            let end = w.order_of(body.value);
            w.facts.ret = w.facts.ret.or(end);
            next.random_fields.append(&mut w.random_fields);
            next.sorted_fields.append(&mut w.sorted_fields);
            found.append(&mut w.found);
            next.fns.insert(key(tcx, o.to_def_id()), w.facts);
        }
        if next == book {
            break;
        }
        book = next;
    }
    if let Some(d) = &dir {
        let _ = std::fs::create_dir_all(d);
        // Only what this crate adds: its callers read every crate below them.
        let mine: BTreeSet<String> = owners.iter().map(|o| key(tcx, o.to_def_id())).collect();
        book.fns.retain(|k, _| mine.contains(k));
        let _ = std::fs::write(d.join(format!("{:?}", tcx.stable_crate_id(LOCAL_CRATE))), book.text());
    }
    let mut seen = HashSet::new();
    found.sort_by_key(|f| (f.span.lo(), f.span.hi()));
    for f in found {
        if seen.insert(f.span) && !excused(tcx, f.span) {
            tcx.dcx().struct_span_warn(f.span, format!("random-order {}: {}", f.kind, f.what)).emit();
        }
    }
}

struct Check;

impl rustc_driver::Callbacks for Check {
    fn after_analysis<'tcx>(&mut self, _: &rustc_interface::interface::Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        check(tcx);
        Compilation::Continue
    }
}

fn main() -> ExitCode {
    // Cargo calls a wrapper with the compiler's own path first.
    let args: Vec<String> = std::env::args().skip(1).collect();
    rustc_driver::catch_with_exit_code(move || rustc_driver::run_compiler(&args, &mut Check))
}
