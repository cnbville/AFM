//! Winners and orders that a hash map's random order can decide.
//!
//! Two equal men in a map come out one first in one run and the other first
//! in the next. `max_by`, a sort or the first match then takes whichever came
//! first, so a tie has to be settled by something of the men's own: the map's
//! key, an `id`, or everything the list holds of them. This file works out
//! which parts of an item a comparison reads and whether they tell any two
//! items apart.
//!
//! The words used below:
//! - An "item" is one element of a walk, named by the pattern that binds it.
//! - A `Path` is a part of it: the fields taken on the way (`(k, v).0`).
//! - A `Marks` is a list of ways to tell the items apart, each a set of parts
//!   that no two items share together (a map's key, `[0]` of its pairs).

use super::*;
use rustc_hir::intravisit::{self, Visitor};

pub type Path = Vec<usize>;
pub type Marks = Vec<BTreeSet<Path>>;

/// The marks of a list and of the lists inside it. `None`: nothing put in yet.
#[derive(Clone, Default, Debug)]
pub struct Shape {
    pub own: Option<Marks>,
    pub inner: Option<Marks>,
}

/// What a value is made of.
#[derive(Clone, Debug)]
pub enum Val {
    /// Part of an item, or a local whose making isn't followed (no path).
    Item(HirId, Path),
    Parts(Vec<Val>),
    /// One of these, by the branch taken.
    Any(Vec<Val>),
    Fixed,
    Unknown,
}

impl Val {
    fn part(&self, i: usize) -> Val {
        match self {
            Val::Item(t, p) => Val::Item(*t, p.iter().copied().chain([i]).collect()),
            Val::Parts(v) => v.get(i).cloned().unwrap_or(Val::Unknown),
            Val::Any(v) => Val::Any(v.iter().map(|x| x.part(i)).collect()),
            _ => Val::Unknown,
        }
    }
    /// Every part of an item it holds.
    fn leaves(&self, out: &mut Vec<(HirId, Path)>) {
        match self {
            Val::Item(t, p) => out.push((*t, p.clone())),
            Val::Parts(v) => v.iter().for_each(|x| x.leaves(out)),
            // A branch's part is only there when it is taken.
            Val::Any(v) => {
                let each: Vec<Vec<_>> = v
                    .iter()
                    .filter(|x| !matches!(x, Val::Fixed))
                    .map(|x| {
                        let mut o = Vec::new();
                        x.leaves(&mut o);
                        o
                    })
                    .collect();
                if let Some((a, rest)) = each.split_first() {
                    out.extend(a.iter().filter(|l| rest.iter().all(|r| r.contains(l))).cloned());
                }
            }
            _ => {}
        }
    }
    /// Where the part `path` of the item `t` is kept in it.
    fn find(&self, t: HirId, path: &[usize]) -> Option<Path> {
        match self {
            Val::Item(u, q) if *u == t && path.starts_with(q) => Some(path[q.len()..].to_vec()),
            Val::Parts(v) => v.iter().enumerate().find_map(|(i, x)| {
                let p = x.find(t, path)?;
                Some([i].into_iter().chain(p).collect())
            }),
            Val::Any(v) => {
                let mut at = v.iter().filter(|x| !matches!(x, Val::Fixed)).map(|x| x.find(t, path));
                let a = at.next()??;
                at.all(|b| b.as_ref() == Some(&a)).then_some(a)
            }
            _ => None,
        }
    }
}

/// Both marks together, one from each.
fn both(a: &Marks, b: &Marks) -> Marks {
    a.iter().flat_map(|x| b.iter().map(move |y| x | y)).collect()
}

pub fn meet(a: Option<Marks>, b: Option<Marks>) -> Option<Marks> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.into_iter().filter(|x| b.contains(x)).collect()),
        (a, b) => a.or(b),
    }
}

/// Calls that hand on the same thing.
const SAME: [&str; 28] = [
    "path",
    "file_name",
    "clone",
    "copied",
    "cloned",
    "to_owned",
    "to_string",
    "as_str",
    "as_ref",
    "as_mut",
    "borrow",
    "unwrap",
    "expect",
    "into",
    "iter",
    "as_deref",
    "index",
    "deref",
    "to_vec",
    "as_slice",
    "into_iter",
    "collect",
    "unwrap_or_default",
    "unwrap_or",
    "ok",
    "by_ref",
    "as_bytes",
    "ok_or",
];

/// Steps of a walk that hand on its items as they are.
const PASS: [&str; 33] = [
    "flatten",
    "iter",
    "iter_mut",
    "into_iter",
    "copied",
    "cloned",
    "filter",
    "inspect",
    "rev",
    "collect",
    "to_vec",
    "clone",
    "take",
    "skip",
    "take_while",
    "skip_while",
    "peekable",
    "by_ref",
    "unwrap",
    "expect",
    "unwrap_or_default",
    "drain",
    "as_slice",
    "as_mut_slice",
    "as_ref",
    "as_mut",
    "par_iter",
    "into_par_iter",
    "step_by",
    "to_owned",
    "values",
    "values_mut",
    "into_values",
];

struct Uses<'w, 'a, 'tcx> {
    w: &'w Walk<'a, 'tcx>,
    /// Declared inside more frames than this.
    deeper: usize,
    hit: bool,
}

impl<'tcx> Visitor<'tcx> for Uses<'_, '_, 'tcx> {
    type NestedFilter = rustc_middle::hir::nested_filter::OnlyBodies;
    fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
        self.w.tcx
    }
    fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
        if let ExprKind::Path(_) = e.kind
            && let Some(l) = self.w.local(e)
            && self.w.depth.get(&l).is_some_and(|d| *d > self.deeper)
        {
            self.hit = true;
        }
        intravisit::walk_expr(self, e);
    }
}

/// Every local an expression names.
struct Mentions<'w, 'a, 'tcx> {
    w: &'w Walk<'a, 'tcx>,
    got: Vec<HirId>,
}

impl<'tcx> Visitor<'tcx> for Mentions<'_, '_, 'tcx> {
    type NestedFilter = rustc_middle::hir::nested_filter::OnlyBodies;
    fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
        self.w.tcx
    }
    fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
        self.got.extend(self.w.local(e));
        intravisit::walk_expr(self, e);
    }
}

/// Every comparison in an expression.
struct Compared<'w, 'a, 'tcx> {
    w: &'w Walk<'a, 'tcx>,
    parts: Vec<(HirId, Path)>,
}

impl<'tcx> Visitor<'tcx> for Compared<'_, '_, 'tcx> {
    type NestedFilter = rustc_middle::hir::nested_filter::OnlyBodies;
    fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
        self.w.tcx
    }
    fn visit_expr(&mut self, e: &'tcx Expr<'tcx>) {
        match e.kind {
            ExprKind::Binary(op, a, b) if op.node.is_comparison() && op.node != BinOpKind::Ne => {
                self.w.val(a).leaves(&mut self.parts);
                self.w.val(b).leaves(&mut self.parts);
            }
            ExprKind::MethodCall(s, r, args, _)
                if matches!(s.ident.as_str(), "cmp" | "partial_cmp" | "total_cmp" | "same_cmp" | "eq" | "cmp_read") =>
            {
                self.w.val(r).leaves(&mut self.parts);
                args.iter().for_each(|a| self.w.val(a).leaves(&mut self.parts));
            }
            ExprKind::Call(f, args) => {
                if let ExprKind::Path(ref q) = f.kind
                    && let Res::Def(_, d) = self.w.tr.qpath_res(q, f.hir_id)
                    && matches!(
                        self.w.tcx.opt_item_name(d).as_ref().map(|s| s.as_str()),
                        Some("cmp" | "partial_cmp" | "total_cmp" | "same_cmp")
                    )
                {
                    args.iter().for_each(|a| self.w.val(a).leaves(&mut self.parts));
                }
            }
            // `is_none_or(|(b, i)| ...)`: its body is walked below.
            _ => {}
        }
        intravisit::walk_expr(self, e);
    }
}

impl<'a, 'tcx> Walk<'a, 'tcx> {
    /// What `e` is made of.
    pub fn val(&self, e: &'tcx Expr<'tcx>) -> Val {
        match e.kind {
            ExprKind::Path(ref q) => match self.local(e) {
                Some(l) => self.vals.get(&l).cloned().unwrap_or(Val::Item(l, Vec::new())),
                None => match self.tr.qpath_res(q, e.hir_id) {
                    Res::Def(..) => Val::Fixed,
                    _ => Val::Unknown,
                },
            },
            ExprKind::Lit(_) => Val::Fixed,
            ExprKind::AddrOf(_, _, x)
            | ExprKind::Unary(_, x)
            | ExprKind::DropTemps(x)
            | ExprKind::Type(x, _)
            | ExprKind::Use(x, _) => self.val(x),
            // A number made wider or turned round is still the same one.
            ExprKind::Cast(x, _) if self.ty(x).is_floating_point() == self.ty(e).is_floating_point() => self.val(x),
            ExprKind::Field(x, name) => match self.tr.opt_field_index(e.hir_id) {
                Some(i) => match self.val(x).part(i.as_usize()) {
                    Val::Unknown if name.as_str() == "id" => self.listed(x),
                    v => v,
                },
                None => Val::Unknown,
            },
            ExprKind::Tup(xs) => Val::Parts(xs.iter().map(|x| self.val(x)).collect()),
            ExprKind::Struct(_, fs, _) => {
                let mut v = Vec::new();
                for f in fs {
                    let Some(i) = self.tr.opt_field_index(f.hir_id) else { return Val::Unknown };
                    let i = i.as_usize();
                    if v.len() <= i {
                        v.resize(i + 1, Val::Unknown);
                    }
                    v[i] = self.val(f.expr);
                }
                Val::Parts(v)
            }
            ExprKind::Block(b, _) => b.expr.map_or(Val::Fixed, |x| self.val(x)),
            ExprKind::If(_, a, b) => Val::Any([Some(a), b].into_iter().flatten().map(|x| self.val(x)).collect()),
            ExprKind::Match(x, _, MatchSource::TryDesugar(_)) => match x.kind {
                ExprKind::Call(_, [x]) => self.val(x),
                _ => Val::Unknown,
            },
            ExprKind::Match(_, arms, _) => Val::Any(arms.iter().map(|a| self.val(a.body)).collect()),
            ExprKind::Ret(_) | ExprKind::Continue(_) | ExprKind::Break(..) => Val::Fixed,
            ExprKind::Call(f, args) => {
                let ExprKind::Path(ref q) = f.kind else { return Val::Unknown };
                let Res::Def(kind, d) = self.tr.qpath_res(q, f.hir_id) else { return Val::Unknown };
                let name = self.short(Some(d));
                match (kind, args) {
                    (DefKind::Ctor(..), [x]) if self.clear(self.ty(e)) => self.val(x),
                    (DefKind::Ctor(..), _) => Val::Parts(args.iter().map(|x| self.val(x)).collect()),
                    (_, [x]) if matches!(name.as_str(), "new" | "from" | "clone") && self.std(d) => self.val(x),
                    _ => Val::Unknown,
                }
            }
            ExprKind::MethodCall(s, x, args, _) => {
                let name = s.ident.as_str();
                if self.callee(e).is_some_and(|d| self.known(d).is_some()) && name != "index" {
                    return Val::Unknown;
                }
                match (name, args) {
                    ("then", [c]) | ("then_with", [c]) => self.closure_val(c),
                    ("then_some", [x]) => self.val(x),
                    // `opt.map(|v| (k, v))` is the closure's tuple.
                    ("map" | "and_then", [c]) if self.wrapper(self.ty(x)) => self.closure_val(c),
                    ("filter", _) if self.wrapper(self.ty(x)) => self.val(x),
                    _ if SAME.contains(&name) => self.val(x),
                    _ => Val::Unknown,
                }
            }
            _ => Val::Unknown,
        }
    }

    /// `people[i].player.id` tells men apart as `i` does.
    fn listed(&self, e: &'tcx Expr<'tcx>) -> Val {
        match e.kind {
            ExprKind::Field(x, _) | ExprKind::AddrOf(_, _, x) => self.listed(x),
            ExprKind::Index(_, i, _) => self.val(i),
            _ => Val::Unknown,
        }
    }

    fn std(&self, d: DefId) -> bool {
        std_crate(&self.path(d))
    }

    fn closure_val(&self, c: &'tcx Expr<'tcx>) -> Val {
        match c.kind {
            ExprKind::Closure(c) => self.val(self.tcx.hir_body(c.body).value),
            _ => Val::Unknown,
        }
    }

    /// The items a list or walk hands out.
    fn item_val(&self, e: &'tcx Expr<'tcx>) -> Val {
        match e.kind {
            ExprKind::MethodCall(s, x, args, _) => match (s.ident.as_str(), args) {
                ("map" | "filter_map" | "map_while", [c]) if !self.wrapper(self.ty(x)) => self.closure_val(c),
                (n, _) if PASS.contains(&n) => self.item_val(x),
                _ => Val::Unknown,
            },
            ExprKind::Array([x]) => self.val(x),
            ExprKind::Block(b, _) => b.expr.map_or(Val::Unknown, |x| self.item_val(x)),
            _ => Val::Unknown,
        }
    }

    /// `Some`, `Reverse` and the like: the one thing inside, nothing added.
    fn clear(&self, t: Ty<'tcx>) -> bool {
        self.wrapper(t) || self.adt(t).is_some_and(|p| p.ends_with("::Reverse") || p.ends_with("::ControlFlow"))
    }

    /// The names in `p` hold the parts of `v`.
    pub fn name(&mut self, p: &'tcx Pat<'tcx>, v: Val) {
        match p.kind {
            PatKind::Binding(m, id, _, sub) => {
                if !matches!(v, Val::Unknown) && (m.1.is_not() || matches!(m.0, hir::ByRef::Yes(..))) {
                    self.vals.insert(id, v.clone());
                }
                if let Some(s) = sub {
                    self.name(s, v);
                }
            }
            PatKind::Ref(q, ..) | PatKind::Deref(q) | PatKind::Guard(q, _) => self.name(q, v),
            PatKind::Tuple(ps, dots) => {
                let n = match self.local_ty(p.hir_id).peel_refs().kind() {
                    ty::Tuple(ts) => ts.len(),
                    _ => ps.len(),
                };
                let gap = n.saturating_sub(ps.len());
                for (i, q) in ps.iter().enumerate() {
                    let at = if dots.as_opt_usize().is_some_and(|d| i >= d) { i + gap } else { i };
                    self.name(q, v.part(at));
                }
            }
            PatKind::TupleStruct(_, ps, _) => {
                let clear = self.clear(self.local_ty(p.hir_id));
                for (i, q) in ps.iter().enumerate() {
                    self.name(q, if clear { v.clone() } else { v.part(i) });
                }
            }
            PatKind::Struct(_, fs, _) => {
                for f in fs {
                    if let Some(i) = self.tr.opt_field_index(f.hir_id) {
                        self.name(f.pat, v.part(i.as_usize()));
                    }
                }
            }
            _ => {}
        }
    }

    /// `let p = x`, for a list `x` in the order `o`.
    pub fn shape_let(&mut self, p: &'tcx Pat<'tcx>, x: &'tcx Expr<'tcx>, o: Order) {
        if let PatKind::Binding(_, id, _, None) = p.kind
            && (o.own | o.inner) & REAL != 0
        {
            let s = self.shape_of(x);
            self.shapes.insert(id, s);
        }
    }

    /// `p` binds the items of a walk over `list`.
    pub fn item(&mut self, p: &'tcx Pat<'tcx>, list: &'tcx Expr<'tcx>) {
        let s = self.shape_of(list);
        self.marks.insert(p.hir_id, s.own.clone().unwrap_or_default());
        self.name(p, Val::Item(p.hir_id, Vec::new()));
        for id in Self::bindings(p) {
            if self.listy(self.local_ty(id)) && s.inner.is_some() {
                self.shapes.insert(id, Shape { own: s.inner.clone(), inner: None });
            }
        }
    }

    /// The types of the parts of `t`, for one made of parts.
    fn part_types(&self, t: Ty<'tcx>) -> Option<Vec<Ty<'tcx>>> {
        let t = t.peel_refs();
        match t.kind() {
            ty::Tuple(ts) => Some(ts.iter().collect()),
            ty::Adt(d, args) if self.clear(t) => self.part_types(args.types().next()?),
            ty::Adt(d, args) if d.is_struct() && !std_crate(&self.path(d.did())) => Some(
                d.all_fields()
                    .map(|f| self.open(self.tcx.type_of(f.did).instantiate(self.tcx, args).skip_normalization()))
                    .collect(),
            ),
            _ => None,
        }
    }

    fn type_at(&self, t: Ty<'tcx>, path: &[usize]) -> Option<Ty<'tcx>> {
        path.iter().try_fold(t, |t, i| self.part_types(t)?.get(*i).copied())
    }

    /// Whether the parts `seen` of an item of type `t` give its part `path`.
    fn covers(&self, t: Ty<'tcx>, path: &[usize], seen: &BTreeSet<Path>) -> bool {
        seen.iter().any(|s| path.starts_with(s))
            || path.len() < 6
                && self.type_at(t, path).and_then(|u| self.part_types(u)).is_some_and(|ts| {
                    (0..ts.len()).all(|i| {
                        let p: Path = path.iter().copied().chain([i]).collect();
                        self.covers(t, &p, seen)
                    })
                })
    }

    /// Whether `seen` tells any two items of the walk apart.
    fn settles(&self, t: Ty<'tcx>, marks: &Marks, seen: &BTreeSet<Path>) -> bool {
        // All of it: two that are equal are the same thing.
        self.covers(t, &[], seen)
            || marks.iter().any(|m| m.iter().all(|p| self.covers(t, p, seen)))
            || seen.iter().any(|p| self.is_id(t, p))
    }

    /// A field named `id`: a man's own number wherever he is listed.
    fn is_id(&self, t: Ty<'tcx>, path: &[usize]) -> bool {
        let Some((i, up)) = path.split_last() else { return false };
        self.type_at(t, up).and_then(|u| self.id_of(u)) == Some(*i)
    }

    fn id_of(&self, u: Ty<'tcx>) -> Option<usize> {
        let mut u = u.peel_refs();
        while self.clear(u)
            && let ty::Adt(_, args) = u.kind()
            && let Some(x) = args.types().next()
        {
            u = x.peel_refs();
        }
        match u.kind() {
            ty::Adt(d, _) if d.is_struct() => d.all_fields().position(|f| f.name.as_str() == "id"),
            _ => None,
        }
    }

    /// The marks left of `list` once `keep` has let only some through: a
    /// part it holds to one value (`k.1 == year`) is the same in all.
    fn filtered(&self, marks: Marks, keep: &'tcx Expr<'tcx>) -> Marks {
        let ExprKind::Closure(c) = keep.kind else { return marks };
        let b = self.tcx.hir_body(c.body);
        let [p] = b.params else { return marks };
        let (t, mut held) = (p.pat.hir_id, Vec::new());
        self.held(b.value, true, t, &mut held);
        let ty = self.local_ty(t);
        marks
            .into_iter()
            .map(|m| m.into_iter().flat_map(|p| held.iter().fold(vec![p], |ps, h| self.less(ty, ps, h))).collect())
            .collect()
    }

    /// The parts of `t` that `e` holds to one value when it is so (`yes`)
    /// or not so.
    fn held(&self, e: &'tcx Expr<'tcx>, yes: bool, t: HirId, out: &mut Vec<Path>) {
        match e.kind {
            ExprKind::Binary(op, a, b) if op.node == if yes { BinOpKind::And } else { BinOpKind::Or } => {
                self.held(a, yes, t, out);
                self.held(b, yes, t, out);
            }
            ExprKind::Unary(UnOp::Not, x) => self.held(x, !yes, t, out),
            ExprKind::Binary(op, a, b) if op.node == if yes { BinOpKind::Eq } else { BinOpKind::Ne } => {
                for (x, y) in [(a, b), (b, a)] {
                    let mut other = Mentions { w: self, got: Vec::new() };
                    other.visit_expr(y);
                    let mine = other.got.iter().any(|l| {
                        let mut v = Vec::new();
                        self.vals.get(l).unwrap_or(&Val::Unknown).leaves(&mut v);
                        v.iter().any(|(u, _)| *u == t)
                    });
                    if !mine {
                        let mut v = Vec::new();
                        self.val(x).leaves(&mut v);
                        out.extend(v.into_iter().filter(|(u, _)| *u == t).map(|(_, p)| p));
                    }
                }
            }
            ExprKind::DropTemps(x) => self.held(x, yes, t, out),
            ExprKind::Block(b, _) => {
                if let Some(x) = b.expr {
                    self.held(x, yes, t, out);
                }
            }
            _ => {}
        }
    }

    /// The parts `ps` without the part `h`.
    fn less(&self, ty: Ty<'tcx>, ps: Vec<Path>, h: &[usize]) -> Vec<Path> {
        ps.into_iter()
            .flat_map(|p| {
                if p.starts_with(h) {
                    return Vec::new();
                }
                match self.type_at(ty, &p).and_then(|u| self.part_types(u)) {
                    Some(ts) if h.starts_with(&p) => {
                        let ps = (0..ts.len()).map(|i| p.iter().copied().chain([i]).collect()).collect();
                        self.less(ty, ps, h)
                    }
                    _ => vec![p],
                }
            })
            .collect()
    }

    /// The marks `from`, of the item `t`, as they sit in `v`.
    fn carried(&self, t: HirId, from: &Marks, v: &Val) -> Marks {
        let ty = self.local_ty(t);
        from.iter()
            .filter_map(|m| {
                let mut out = BTreeSet::new();
                for p in m {
                    self.carry(ty, t, p, v, &mut out)?;
                }
                Some(out)
            })
            .collect()
    }

    fn carry(&self, ty: Ty<'tcx>, t: HirId, p: &[usize], v: &Val, out: &mut BTreeSet<Path>) -> Option<()> {
        if let Some(q) = v.find(t, p) {
            out.insert(q);
            return Some(());
        }
        let n = self.part_types(self.type_at(ty, p)?)?.len();
        for i in 0..n {
            let q: Path = p.iter().copied().chain([i]).collect();
            self.carry(ty, t, &q, v, out)?;
        }
        Some(())
    }

    /// The marks of a hash table's own walk.
    fn table_marks(&self, t: Ty<'tcx>, how: &str) -> Marks {
        let ty::Adt(d, args) = t.peel_refs().kind() else { return Marks::new() };
        let set = self.path(d.did()).ends_with("::HashSet");
        let at = |p: &[usize]| BTreeSet::from([p.to_vec()]);
        if set || how.contains("keys") {
            return vec![at(&[])];
        }
        // A man kept in the map by his number carries it as `id`.
        let id = args.types().nth(1).and_then(|v| self.id_of(v));
        match (how.contains("values"), id) {
            (true, Some(i)) => vec![at(&[i])],
            (true, None) => Marks::new(),
            (false, Some(i)) => vec![at(&[0]), at(&[1, i])],
            (false, None) => vec![at(&[0])],
        }
    }

    /// How the items of the list or walk `e` can be told apart.
    pub fn shape_of(&self, e: &'tcx Expr<'tcx>) -> Shape {
        let own = |m: Marks| Shape { own: Some(m), inner: None };
        if self.is_table(self.ty(e)) && !matches!(e.kind, ExprKind::Block(..)) {
            let mut s = self.shape_in(e);
            s.own = Some(self.table_marks(self.ty(e), ""));
            return s;
        }
        // A file has its own path in its folder.
        let mut t = self.ty(e).peel_refs();
        while self.wrapper(t)
            && let ty::Adt(_, args) = t.kind()
            && let Some(u) = args.types().next()
        {
            t = u;
        }
        if self.adt(t).is_some_and(|p| p.starts_with("std::fs::") && p.ends_with("::ReadDir")) {
            return own(vec![BTreeSet::from([Vec::new()])]);
        }
        match self.shape_in(e) {
            s if s.own.is_some() || s.inner.is_some() => s,
            _ => own(Marks::new()),
        }
    }

    fn shape_in(&self, e: &'tcx Expr<'tcx>) -> Shape {
        match e.kind {
            ExprKind::Path(_) => self.local(e).and_then(|l| self.shapes.get(&l).cloned()).unwrap_or_default(),
            ExprKind::AddrOf(_, _, x)
            | ExprKind::Unary(UnOp::Deref, x)
            | ExprKind::DropTemps(x)
            | ExprKind::Type(x, _)
            | ExprKind::Use(x, _) => self.shape_of(x),
            ExprKind::Block(b, _) => b.expr.map(|x| self.shape_of(x)).unwrap_or_default(),
            ExprKind::Index(x, i, _) => {
                let s = self.shape_of(x);
                let range = self.adt(self.ty(i)).is_some_and(|p| p.contains("::ops::range::"));
                if range { s } else { Shape { own: s.inner, inner: None } }
            }
            ExprKind::If(_, a, Some(b)) => {
                let (a, b) = (self.shape_of(a), self.shape_of(b));
                Shape { own: meet(a.own, b.own), inner: meet(a.inner, b.inner) }
            }
            ExprKind::MethodCall(seg, r, args, _) => {
                let name = seg.ident.as_str();
                let table = self.is_table(self.ty(r));
                if table && matches!(name, "keys" | "into_keys" | "values" | "values_mut" | "into_values") {
                    let inner = self.shape_of(r).inner;
                    return Shape { own: Some(self.table_marks(self.ty(r), name)), inner };
                }
                if self.callee(e).is_some_and(|d| self.known(d).is_some()) {
                    return Shape::default();
                }
                match (name, args) {
                    ("map" | "filter_map" | "map_while", [c]) if !self.wrapper(self.ty(r)) => {
                        Shape { own: Some(self.through(r, c, |w, b| w.val(b))), inner: None }
                    }
                    ("flat_map", [c]) => {
                        let mut m = self.through(r, c, |w, b| w.item_val(b));
                        if let ExprKind::Closure(c) = c.kind {
                            let b = self.tcx.hir_body(c.body).value;
                            if self.order_of(b).own & REAL != 0 {
                                m = both(&m, &self.shape_of(b).own.unwrap_or_default());
                            }
                        }
                        Shape { own: Some(m), inner: None }
                    }
                    ("filter", [c]) => {
                        let s = self.shape_of(r);
                        Shape { own: s.own.map(|m| self.filtered(m, c)), inner: s.inner }
                    }
                    (n, _) if PASS.contains(&n) => self.shape_of(r),
                    (n, _) if ELEMENT.contains(&n) && !self.wrapper(self.ty(r)) => {
                        Shape { own: self.shape_of(r).inner, inner: None }
                    }
                    (n, _) if ELEMENT.contains(&n) => self.shape_of(r),
                    _ => Shape::default(),
                }
            }
            _ => Shape::default(),
        }
    }

    fn through(&self, r: &'tcx Expr<'tcx>, c: &'tcx Expr<'tcx>, v: impl Fn(&Self, &'tcx Expr<'tcx>) -> Val) -> Marks {
        let ExprKind::Closure(c) = c.kind else { return Marks::new() };
        let b = self.tcx.hir_body(c.body);
        let [p] = b.params else { return Marks::new() };
        self.carried(p.pat.hir_id, &self.shape_of(r).own.unwrap_or_default(), &v(self, b.value))
    }

    /// `v` goes into the list `e` inside the open frames.
    pub fn put(&mut self, e: &'tcx Expr<'tcx>, x: &'tcx Expr<'tcx>, many: bool) {
        let p = self.place(e);
        let Some(r) = p.root else { return };
        let depth = self.depth.get(&r).copied().unwrap_or(0);
        let v = if many { self.item_val(x) } else { self.val(x) };
        let mut m: Option<Marks> = None;
        for f in self.frames.iter().skip(depth) {
            if f.order & REAL == 0 {
                continue;
            }
            let c = match f.item {
                Some(t) => self.carried(t, self.marks.get(&t).unwrap_or(&Marks::new()), &v),
                None => Marks::new(),
            };
            m = Some(m.map_or(c.clone(), |m| both(&m, &c)));
        }
        if many && self.arg_order(None, 0, x).own & REAL != 0 {
            let c = self.shape_of(x).own.unwrap_or_default();
            m = Some(m.map_or(c.clone(), |m| both(&m, &c)));
        }
        // Put in with no random walk round it: nothing known to tell it by.
        let m = m.unwrap_or_default();
        let s = self.shapes.entry(r).or_default();
        if p.bare {
            s.own = meet(s.own.take(), Some(m));
        } else {
            s.inner = meet(s.inner.take(), Some(m));
        }
    }

    /// The parts of an item that `sort_by_key`'s or `max_by`'s closure reads.
    fn compared(&self, c: &'tcx Expr<'tcx>, key: bool) -> BTreeSet<Path> {
        let ExprKind::Closure(c) = c.kind else {
            // `sort_by(f64::same_cmp)`, `max_by(f64::total_cmp)`.
            if let ExprKind::Path(ref q) = c.kind
                && let Res::Def(_, d) = self.tr.qpath_res(q, c.hir_id)
                && matches!(self.short(Some(d)).as_str(), "cmp" | "partial_cmp" | "total_cmp" | "same_cmp")
            {
                return BTreeSet::from([Vec::new()]);
            }
            return BTreeSet::new();
        };
        let b = self.tcx.hir_body(c.body);
        let mine: Vec<HirId> = b.params.iter().map(|p| p.pat.hir_id).collect();
        let mut got = Vec::new();
        if key {
            self.val(b.value).leaves(&mut got);
        } else {
            let mut s = Compared { w: self, parts: Vec::new() };
            s.visit_expr(b.value);
            got = s.parts;
        }
        // Both sides have to read the same part.
        got.iter()
            .filter(|(t, p)| mine.contains(t) && mine.iter().all(|m| got.contains(&(*m, p.clone()))))
            .map(|(_, p)| p.clone())
            .collect()
    }

    fn item_type(&self, c: &'tcx Expr<'tcx>) -> Option<Ty<'tcx>> {
        let ExprKind::Closure(c) = c.kind else { return None };
        Some(self.local_ty(self.tcx.hir_body(c.body).params.first()?.pat.hir_id))
    }

    /// Whether the value changes with the walk: it reads something from
    /// inside the frame `at`.
    fn reads_walk(&self, e: &'tcx Expr<'tcx>, at: usize) -> bool {
        let mut u = Uses { w: self, deeper: at, hit: false };
        u.visit_expr(e);
        u.hit
    }

    pub fn tie(&mut self, order: u64, span: Span, what: String) {
        if excused(self.tcx, span.source_callsite()) {
            return;
        }
        self.facts.ties |= order & !REAL;
        if order & REAL != 0 {
            self.found.push(Finding { span: span.source_callsite(), kind: "tie", what });
        }
    }

    /// A method that takes a winner or an order from the walk `r`.
    pub fn picks(&mut self, e: &'tcx Expr<'tcx>, name: &str, r: &'tcx Expr<'tcx>, args: &'tcx [Expr<'tcx>], own: u64) {
        let own = own & !THREADS;
        if own == 0 || self.wrapper(self.ty(r)) {
            return;
        }
        let bare = name.trim_start_matches("par_");
        if bare == "collect" {
            self.collides(e, r, own);
            return;
        }
        match (bare, args) {
            (
                "sort_by"
                | "sort_unstable_by"
                | "max_by"
                | "min_by"
                | "sort_by_key"
                | "sort_unstable_by_key"
                | "sort_by_cached_key"
                | "max_by_key"
                | "min_by_key"
                | "select_nth_unstable_by"
                | "select_nth_unstable_by_key"
                | "sorted_by"
                | "sorted_by_key",
                [.., c],
            ) => {
                let seen = self.compared(c, name.ends_with("key"));
                let marks = self.shape_of(r).own.unwrap_or_default();
                let whole = seen.contains(&Vec::new());
                if !whole && !self.item_type(c).is_some_and(|t| self.settles(t, &marks, &seen)) {
                    let what = if bare.contains("sort") { "equal items stay" } else { "a tie is settled" };
                    self.tie(own, e.span, format!("`{name}`: {what} in a hash map's random order"));
                }
            }
            ("find", [c])
                if self.filtered(self.shape_of(r).own.unwrap_or_default(), c).iter().any(BTreeSet::is_empty) => {}
            (
                "next" | "nth" | "last" | "find" | "find_map" | "take" | "skip" | "position" | "first" | "enumerate"
                | "zip" | "truncate" | "pop" | "swap_remove" | "take_while" | "skip_while" | "step_by" | "chunks",
                _,
            ) => {
                self.tie(own, e.span, format!("`{name}` takes what comes first in a hash map's random order"));
            }
            _ => {}
        }
    }

    /// `collect` into a map: the last of two items with one key stays.
    fn collides(&mut self, e: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>, own: u64) {
        let mut t = self.ty(e);
        while self.wrapper(t)
            && let ty::Adt(_, args) = t.kind()
            && let Some(u) = args.types().next()
        {
            t = u;
        }
        let ty::Adt(d, args) = t.kind() else { return };
        let path = self.path(d.did());
        if !(path.ends_with("::HashMap") || path.ends_with("::BTreeMap")) {
            return;
        }
        let Some(key) = args.types().next() else { return };
        let marks = self.shape_of(r).own.unwrap_or_default();
        let kept = |m: &BTreeSet<Path>| m.iter().all(|p| p.first() == Some(&0));
        // The value may be one number for all (`(k, 0.0)`).
        let fixed = matches!(self.item_val(r), Val::Parts(v) if matches!(v.get(1), Some(Val::Fixed)));
        if !marks.iter().any(kept) && !fixed && !matches!(key.kind(), ty::Param(_)) {
            self.tie(own, e.span, "two items can share a key, and the last of a hash map's random order stays".into());
        }
    }

    /// `out.entry(k).or_insert(v)` for each of a random walk: the first
    /// one's `v` stays.
    pub fn first_in(&mut self, e: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>, v: &'tcx Expr<'tcx>) {
        let p = self.place(r);
        let Some(root) = p.root else { return };
        let depth = self.depth.get(&root).copied().unwrap_or(0);
        let Some((i, order)) = self.frames.iter().enumerate().skip(depth).find_map(|(i, f)| {
            let o = f.order & !THREADS;
            (o != 0 && !self.its_own(f, &p)).then_some((i, o))
        }) else {
            return;
        };
        if self.reads_walk(v, i) {
            self.tie(
                order,
                e.span,
                "two items can share this key, and the first of a hash map's random order stays".into(),
            );
        }
    }

    /// `best = x` in a random walk: the last one that passed the test.
    pub fn kept(&mut self, l: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>, span: Span) {
        let p = self.place(l);
        let depth = match p.root {
            Some(r) => self.depth.get(&r).copied().unwrap_or(0),
            None if p.global => 0,
            None => return,
        };
        let Some((i, order)) = self.frames.iter().enumerate().skip(depth).find_map(|(i, f)| {
            let o = f.order & !THREADS;
            (o != 0 && !self.its_own(f, &p)).then_some((i, o))
        }) else {
            return;
        };
        if !self.reads_walk(r, i) || self.mentions(l, r) || self.told(r, i) {
            return;
        }
        self.tie(order, span, "the one kept is the last of a hash map's random order to pass the test".into());
    }

    /// Whether the tests round this place settle which item gets here: they
    /// hold it to one (`k == me`), or weigh all of it, or something of its
    /// own, against what is kept so far.
    fn told(&self, r: &'tcx Expr<'tcx>, at: usize) -> bool {
        let mut tests = Vec::new();
        for (c, n, yes) in &self.tests {
            if *n > at {
                self.parted(c, *yes, &mut tests);
            }
        }
        let mut weighed = Compared { w: self, parts: Vec::new() };
        for (c, _) in &tests {
            let mut m = Mentions { w: self, got: Vec::new() };
            m.visit_expr(c);
            if m.got.iter().any(|l| self.changes(*l) && self.depth.get(l).is_some_and(|d| *d <= at)) {
                weighed.visit_expr(c);
            }
        }
        let weighed = weighed.parts;
        let v = self.val(r);
        let mut need = Vec::new();
        v.leaves(&mut need);
        let has = |(t, p): &(HirId, Path)| weighed.iter().any(|(u, q)| u == t && p.starts_with(q));
        if !need.is_empty() && !self.loose(&v) && need.iter().all(has) {
            return true;
        }
        self.frames[at..].iter().filter(|f| f.order & REAL != 0).all(|f| {
            let Some(t) = f.item else { return false };
            let mut held = Vec::new();
            tests.iter().for_each(|(c, yes)| self.held(c, *yes, t, &mut held));
            let seen: BTreeSet<Path> =
                weighed.iter().filter(|(u, _)| *u == t).map(|(_, p)| p.clone()).chain(held).collect();
            self.marks.get(&t).is_some_and(|m| self.settles(self.local_ty(t), m, &seen))
        })
    }

    /// `a && b` as two tests, and `a || b` where neither is so (`yes`).
    fn parted(&self, e: &'tcx Expr<'tcx>, yes: bool, out: &mut Vec<(&'tcx Expr<'tcx>, bool)>) {
        match e.kind {
            ExprKind::Binary(op, a, b) if op.node == if yes { BinOpKind::And } else { BinOpKind::Or } => {
                self.parted(a, yes, out);
                self.parted(b, yes, out);
            }
            ExprKind::Unary(UnOp::Not, x) => self.parted(x, !yes, out),
            ExprKind::DropTemps(x) => self.parted(x, yes, out),
            _ => out.push((e, yes)),
        }
    }

    /// Whether the local is a `mut` one.
    fn changes(&self, l: HirId) -> bool {
        matches!(self.tcx.hir_node(l), hir::Node::Pat(Pat { kind: PatKind::Binding(m, ..), .. }) if !m.1.is_not())
    }

    /// Whether part of it isn't followed.
    fn loose(&self, v: &Val) -> bool {
        match v {
            Val::Unknown => true,
            Val::Parts(v) => v.iter().any(|x| self.loose(x)),
            // `if c { a } else { b }` holds neither for sure.
            Val::Any(v) => {
                let each: Vec<Vec<_>> = v
                    .iter()
                    .map(|x| {
                        let mut o = Vec::new();
                        x.leaves(&mut o);
                        o
                    })
                    .filter(|o| !o.is_empty())
                    .collect();
                v.iter().any(|x| self.loose(x)) || each.windows(2).any(|w| w[0] != w[1])
            }
            _ => false,
        }
    }

    fn mentions(&self, l: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>) -> bool {
        let sm = self.tcx.sess.source_map();
        let (Ok(a), Ok(b)) = (sm.span_to_snippet(l.span), sm.span_to_snippet(r.span)) else { return false };
        b.contains(a.trim_start_matches('*'))
    }

    /// Whether the place `p` is the item's own: found by its key or by
    /// whatever else tells it from the others.
    fn its_own(&self, f: &Frame, p: &Place) -> bool {
        if !f.keys.is_empty() && f.keys.is_subset(&p.keys) {
            return true;
        }
        let Some(t) = f.item else { return false };
        let mut got = Vec::new();
        p.keys.iter().for_each(|k| self.vals.get(k).unwrap_or(&Val::Unknown).leaves(&mut got));
        let seen: BTreeSet<Path> = got.into_iter().filter(|(u, _)| *u == t).map(|(_, p)| p).collect();
        !seen.is_empty() && self.marks.get(&t).is_some_and(|m| self.settles(self.local_ty(t), m, &seen))
    }

    /// Something from a random walk handed back from the middle of it.
    pub fn handed(&mut self, x: &'tcx Expr<'tcx>, span: Span) {
        if let Some((i, order)) = self
            .frames
            .iter()
            .enumerate()
            .skip(self.base)
            .find_map(|(i, f)| (f.order & !THREADS != 0).then_some((i, f.order & !THREADS)))
            && self.reads_walk(x, i)
            && !self.told(x, i)
        {
            self.tie(order, span, "the first match of a hash map's random order is handed back".into());
        }
    }

    /// `out.insert(k, v)` for each of a random walk, where two can share `k`.
    pub fn overwrites(&mut self, e: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>, k: &'tcx Expr<'tcx>, v: &'tcx Expr<'tcx>) {
        let p = self.place(r);
        let depth = match p.root {
            Some(r) => self.depth.get(&r).copied().unwrap_or(0),
            None => return,
        };
        let Some((i, order)) = self.frames.iter().enumerate().skip(depth).find_map(|(i, f)| {
            let o = f.order & !THREADS;
            (o != 0 && !self.its_own(f, &p)).then_some((i, o))
        }) else {
            return;
        };
        if !self.reads_walk(v, i) {
            return;
        }
        let mut seen = Vec::new();
        self.val(k).leaves(&mut seen);
        let ok = self.frames[i..].iter().filter(|f| f.order & REAL != 0).all(|f| {
            let Some(t) = f.item else { return false };
            let seen: BTreeSet<Path> = seen.iter().filter(|(u, _)| *u == t).map(|(_, p)| p.clone()).collect();
            self.marks.get(&t).is_some_and(|m| self.settles(self.local_ty(t), m, &seen))
        });
        if !ok {
            self.tie(
                order,
                e.span,
                "two items can share this key, and the last of a hash map's random order stays".into(),
            );
        }
    }

    /// Whether `e` is a source of random numbers.
    pub fn is_dice(&self, e: &'tcx Expr<'tcx>) -> bool {
        self.adt(self.ty(e)).is_some_and(|p| p.ends_with("Rng"))
    }

    pub fn dice(&mut self, e: &'tcx Expr<'tcx>, r: &'tcx Expr<'tcx>) {
        let p = self.place(r);
        let Some(root) = p.root else { return };
        let depth = self.depth.get(&root).copied().unwrap_or(0);
        let order = self.frames.iter().skip(depth).fold(0, |o, f| o | f.order) & !THREADS;
        if order != 0 {
            self.tie(order, e.span, "random numbers drawn in a hash map's random order".into());
        }
    }
}
