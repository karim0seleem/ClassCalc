//! The MENU apps: Matrix, Vector, Statistics, Spreadsheet,
//! Table, Equation, Inequality and Ratio.
use crate::calc::*;
use crate::data;
use crate::display::*;
use crate::engine::*;
use crate::num::*;
use crate::solvers::{self as s, Stats, REGRESSIONS};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type Run = Rc<dyn Fn(&mut Calc, &[Num])>;
pub enum Table {
    Mat(String),
    Vct(String),
    Stat,
    /// labelled parameters
    Form { look: Look, title: String, names: Vec<&'static str>, values: Vec<Num>, run: Run, back: Act },
    /// one row of coefficients
    Coef { title: String, values: Vec<Num>, run: Run },
    Linear(Vec<Vec<Num>>),
    Values { xs: Vec<Num>, cols: Vec<Vec<Option<Num>>> },
    Sheet,
}
pub struct Grid {
    pub kind: Table,
    pub r: usize,
    pub c: usize,
    ed: Editor,
    editing: bool,
    /// where a cell reference is being taken for the formula at (r, c)
    grab: Option<(usize, usize)>,
}
#[derive(Clone)]
pub struct Cell {
    formula: Option<Vec<Node>>,
    value: Option<Num>,
}
const COLS: [&str; 5] = ["A", "B", "C", "D", "E"];
// ⅹ is the upright letter
const POLY: [&str; 3] = ["aⅹ²+bⅹ+c", "aⅹ³+bⅹ²+cⅹ+d", "aⅹ⁴+bⅹ³+cⅹ²+dⅹ+e"];
/// The same in large letters, where the longest one is shortened
const POLY_SHORT: [&str; 3] = ["aⅹ²+bⅹ+c", "aⅹ³+bⅹ²+cⅹ+d", "aⅹ⁴+bⅹ³+∙∙∙+e"];
fn zeros(n: usize) -> Vec<Num> {
    vec![Num::int(0); n]
}
fn cell_name(r: usize, c: usize) -> String {
    format!("{}{}", COLS[c], r + 1)
}
fn half(label: &str, t: &'static str) -> Item {
    Item { half: true, ..put(label, t) }
}
fn put(label: impl Into<String>, t: &'static str) -> Item {
    item(label, move |c| c.put(t))
}

impl Calc {
    pub fn start(&mut self, app: App) {
        self.app = app;
        self.clear_line();
        self.clear_history(); // history is per app: Base-N keeps integers, others real values
        self.base = Base::Dec;
        match app {
            App::Matrix => self.define_matrix(),
            App::Vector => self.define_vector(),
            App::Statistics => self.stat_select(),
            App::Spreadsheet => self.grid(Table::Sheet),
            App::Table => self.stack.push(Screen::Function { second: false, ed: Editor::with(&self.fx.clone()) }),
            App::Equation => self.equation(),
            App::Inequality => self.inequality(),
            App::Ratio => self.ratio(),
            _ => {}
        }
    }
    pub(crate) fn grid(&mut self, kind: Table) {
        self.stack.push(Screen::Grid(Grid { kind, r: 0, c: 0, ed: Editor::default(), editing: false, grab: None }));
    }

    /* ---------- the table editor ---------- */
    fn grid_size(&self, g: &Grid) -> (usize, usize) {
        match &g.kind {
            Table::Mat(n) => self.mats.get(n).map_or((1, 1), |m| (m.len(), m[0].len())),
            Table::Vct(n) => (self.vcts.get(n).map_or(1, Vec::len), 1),
            Table::Stat => ((self.stat_rows.len() + 1).min(160), 1 + (self.stat_kind > 0) as usize + self.set.stat_freq as usize),
            Table::Form { names, .. } => (names.len(), 1),
            Table::Coef { values, .. } => (1, values.len()),
            Table::Linear(m) => (m.len(), m.len() + 1),
            Table::Values { xs, cols } => (xs.len(), 1 + cols.len()),
            Table::Sheet => (45, 5),
        }
    }
    /// statistics column on screen -> x, y or frequency
    fn stat_col(&self, c: usize) -> usize {
        if self.stat_kind == 0 && c == 1 { 2 } else { c }
    }
    fn grid_get(&self, g: &Grid, r: usize, c: usize) -> Option<Res<Num>> {
        match &g.kind {
            Table::Mat(n) => self.mats.get(n).map(|m| Ok(m[r][c].clone())),
            Table::Vct(n) => self.vcts.get(n).map(|v| Ok(v[r].clone())),
            Table::Stat => self.stat_rows.get(r).map(|x| Ok(x[self.stat_col(c)].clone())),
            Table::Form { values, .. } => Some(Ok(values[r].clone())),
            Table::Coef { values, .. } => Some(Ok(values[c].clone())),
            Table::Linear(m) => Some(Ok(m[r][c].clone())),
            Table::Values { xs, cols } => Some(if c == 0 { Ok(xs[r].clone()) } else { cols[c - 1][r].clone().ok_or(Err::Math) }),
            Table::Sheet => {
                let n = cell_name(r, c);
                self.cells.contains_key(&n).then(|| self.cell_value(&n))
            }
        }
    }
    fn grid_set(&mut self, g: &mut Grid, nodes: &[Node]) -> Res<()> {
        let (r, c) = (g.r, g.c);
        if let Table::Sheet = g.kind {
            return self.set_cell(&cell_name(r, c), nodes);
        }
        let v = self.eval_real(nodes)?;
        match &mut g.kind {
            Table::Mat(n) => { self.mats.get_mut(n).ok_or(Err::Dimension)?[r][c] = v }
            Table::Vct(n) => { self.vcts.get_mut(n).ok_or(Err::Dimension)?[r] = v }
            Table::Stat => {
                let k = self.stat_col(c);
                if r >= self.stat_rows.len() {
                    self.stat_rows.push([Num::int(0), Num::int(0), Num::int(1)]);
                }
                self.stat_rows[r][k] = v;
                self.stats = None;
            }
            Table::Form { values, .. } => values[r] = v,
            Table::Coef { values, .. } => values[c] = v,
            Table::Linear(m) => m[r][c] = v,
            Table::Values { xs, cols } if c == 0 => {
                for (k, col) in cols.iter_mut().enumerate() {
                    col[r] = self.table_value(if k == 0 { &self.fx } else { &self.gx }, &v);
                }
                xs[r] = v;
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn app_key(&mut self, a: &str) {
        let line = self.line_form();
        match self.stack.last_mut() {
            Some(Screen::Function { ed, .. }) => match a {
                "eq" => self.function_done(),
                "ac" => ed.clear(),
                _ => { type_into(ed, a, line); }
            },
            Some(Screen::Fill { eds, at, old, .. }) => match (a, old.is_some()) {
                ("ac", true) => eds[*at] = old.take().unwrap(),
                ("eq", true) => {
                    if *at == 1 {
                        if let Err(e) = range(&eds[1].root) {
                            return self.soft_fail(e);
                        }
                    }
                    *old = None;
                    *at = 1;
                }
                ("up" | "down", true) => eds[*at].go(a == "down"),
                ("up", false) => *at = 0,
                ("down", false) => *at = 1,
                ("ac", false) => { self.stack.pop(); }
                ("eq", false) if eds[*at].is_empty() => self.soft_fail(Err::Syntax),
                ("eq", false) if *at == 0 => *at = 1,
                ("eq", false) => self.fill_done(),
                ("left" | "del", false) => {}
                ("right", false) => {
                    *old = Some(eds[*at].clone());
                    eds[*at].go(false);
                }
                (_, true) => { type_into(&mut eds[*at], a, true); }
                (_, false) => {
                    // typing replaces what the line held
                    let mut ed = Editor::default();
                    if type_into(&mut ed, a, true) {
                        *old = Some(std::mem::replace(&mut eds[*at], ed));
                    }
                }
            },
            // a matrix or vector answer: any other key goes on with the calculation line
            Some(Screen::Grid(Grid { kind: Table::Mat(n) | Table::Vct(n), .. })) if n == "Ans" && !matches!(a, "up" | "down" | "left" | "right" | "eq") => {
                self.stack.pop();
                self.line_key(a);
            }
            Some(Screen::Grid(_)) => {
                // take the grid off the stack so it and the calculator can both be changed
                let depth = self.stack.len() - 1;
                let Some(Screen::Grid(mut g)) = self.stack.pop() else { return };
                if self.grid_key(&mut g, a) {
                    self.stack.insert(depth, Screen::Grid(g));
                }
            }
            _ => {}
        }
    }
    /// Returns false when the grid should close
    fn grid_key(&mut self, g: &mut Grid, a: &str) -> bool {
        let (rows, cols) = self.grid_size(g);
        if let Some((r, c)) = g.grab {
            match a {
                "up" => g.r = g.r.saturating_sub(1),
                "down" => g.r = (g.r + 1).min(rows - 1),
                "left" => g.c = g.c.saturating_sub(1),
                "right" => g.c = (g.c + 1).min(cols - 1),
                "eq" | "ac" => {
                    if a == "eq" {
                        for t in cell_name(g.r, g.c).chars() {
                            g.ed.insert(&t.to_string());
                        }
                    }
                    (g.r, g.c, g.grab) = (r, c, None);
                }
                _ => {}
            }
            return true;
        }
        if let (Some((r, c, cut)), "eq" | "ac") = (self.clip, a) {
            if a == "ac" {
                self.clip = None;
            } else if let Err(e) = self.paste((r, c), (g.r, g.c), cut) {
                self.soft_fail(e);
            }
            return true;
        }
        if g.editing {
            match a {
                "eq" => {
                    let nodes = std::mem::take(&mut g.ed).root;
                    g.editing = false;
                    match self.grid_set(g, &nodes) {
                        Err(e) => self.soft_fail(e),
                        Ok(()) => {
                            let rows = self.grid_size(g).0;
                            let across = matches!(g.kind, Table::Mat(_) | Table::Vct(_) | Table::Coef { .. } | Table::Linear(_));
                            if across && g.c + 1 < cols {
                                g.c += 1;
                            } else if g.r + 1 < rows {
                                g.r += 1;
                                g.c = if across { 0 } else { g.c };
                            }
                        }
                    }
                }
                "ac" => { g.ed = Editor::default(); g.editing = false; }
                _ => { type_into(&mut g.ed, a, true); }
            }
            return true;
        }
        match a {
            "up" => g.r = g.r.saturating_sub(1),
            // the list of data goes round
            "down" if matches!(g.kind, Table::Stat) && g.r + 1 >= rows => g.r = 0,
            "down" => g.r = (g.r + 1).min(rows - 1),
            "left" => g.c = g.c.saturating_sub(1),
            "right" => g.c = (g.c + 1).min(cols - 1),
            "eq" => self.grid_done(g),
            "ac" => match &g.kind {
                Table::Sheet => {}
                Table::Stat => { self.stats = self.make_stats().ok(); return false; }
                Table::Form { back, .. } => { back.clone()(self); return false; }
                _ => return false,
            },
            "del" => {
                match &mut g.kind {
                    Table::Stat if g.r < self.stat_rows.len() => { self.stat_rows.remove(g.r); self.stats = None; }
                    Table::Sheet => { self.cells.remove(&cell_name(g.r, g.c)); }
                    _ => {}
                }
                g.r = g.r.min(self.grid_size(g).0 - 1);
            }
            "ins" | "undo" => {}
            _ => { type_into(&mut g.ed, a, true); g.editing = !g.ed.is_empty(); }
        }
        true
    }
    fn grid_done(&mut self, g: &Grid) {
        match &g.kind {
            Table::Form { values, run, .. } | Table::Coef { values, run, .. } => run.clone()(self, values),
            Table::Linear(m) => match s::simultaneous(m) {
                Ok(s::Linear::Unique(x)) => self.answers(x.into_iter().zip(["ⅹ=", "y=", "z=", "t="]).map(|(v, n)| Answer { head: vec![n.into()], what: Found::Value(Val::R(v)) }).collect()),
                Ok(s::Linear::NoSolution) => self.nothing("No Solution"),
                Ok(s::Linear::Infinite) => self.nothing("Infinite Solution"),
                Err(e) => self.soft_fail(e),
            },
            _ => {}
        }
    }
    fn nothing(&mut self, s: &'static str) {
        self.answers(vec![Answer { head: vec![], what: Found::Message(s) }]);
    }
    /// Move the cell cursor with the mouse
    pub fn select(&mut self, r: usize, c: usize) {
        if let Some(Screen::Grid(g)) = self.stack.last_mut() {
            (g.r, g.c) = (r, c);
            if g.grab.is_none() {
                g.editing = false;
                g.ed = Editor::default();
            }
        }
    }
    pub(crate) fn grid_frame(&self, g: &Grid) -> Frame {
        let (rows, cols) = self.grid_size(g);
        let title = match &g.kind {
            Table::Mat(n) => format!("Mat{n}="),
            Table::Vct(n) => format!("Vct{n}="),
            Table::Form { title, .. } => self.t(title),
            Table::Coef { title, .. } => title.clone(),
            _ => String::new(),
        };
        let names = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let heads: Vec<String> = match &g.kind {
            Table::Mat(_) | Table::Vct(_) => (1..=cols).map(|i| i.to_string()).collect(),
            Table::Stat => names(match (self.stat_kind > 0, self.set.stat_freq) { (true, true) => &["x", "y", "Freq"], (true, false) => &["x", "y"], (false, true) => &["x", "Freq"], _ => &["x"] }),
            Table::Form { .. } => vec![String::new()],
            Table::Coef { .. } | Table::Linear(_) => names(&["a", "b", "c", "d", "e"][..cols]),
            Table::Values { .. } => names(&["x", "f(x)", "g(x)"][..cols]),
            Table::Sheet => names(&COLS),
        };
        let look = match &g.kind {
            Table::Mat(_) | Table::Vct(_) => Look::Matrix,
            Table::Coef { .. } => Look::Polynomial,
            Table::Linear(_) => Look::Linear,
            Table::Form { look, .. } => *look,
            Table::Sheet => Look::Sheet,
            _ => Look::Columns,
        };
        let (h, w) = (4, match look { Look::Polynomial => 5, Look::Linear => 3, _ => 4 });
        let r0 = (g.r + 1).saturating_sub(h);
        let c0 = (g.c + 1).saturating_sub(w);
        let shown_cols = c0..cols.min(c0 + w);
        let mut grid_rows: Vec<GridRow> = (r0..rows.min(r0 + h)).map(|r| GridRow {
            label: match &g.kind { Table::Form { names, .. } => self.t(names[r]), Table::Coef { .. } => String::new(), _ => (r + 1).to_string() },
            cells: shown_cols.clone().map(|c| {
                let t = match self.grid_get(g, r, c) { None => String::new(), Some(Ok(n)) => short(n.v, matches!(look, Look::Polynomial | Look::Linear)), Some(Err(_)) => "ERROR".into() };
                (r, c, t, r == g.r && c == g.c)
            }).collect(),
        }).collect();
        // an unfinished list shows the numbers of the rows to come
        for n in r0 + grid_rows.len()..r0 + 4 {
            if n < match &g.kind { Table::Stat => 160, Table::Values { cols, .. } => 45 / cols.len(), _ => 0 } {
                grid_rows.push(GridRow { label: (n + 1).to_string(), cells: vec![] });
            }
        }
        let formula = self.cells.get(&cell_name(g.r, g.c.min(4))).and_then(|c| c.formula.as_ref()).filter(|_| matches!(g.kind, Table::Sheet) && self.set.show_formula);
        let bottom = if g.editing {
            expression(&g.ed.root, Some(&g.ed), true)
        } else if let Some(f) = formula {
            Rich::Row(vec![text("="), expression(f, None, true)])
        } else {
            match self.grid_get(g, g.r, g.c) { Some(Ok(n)) => match real(&n, &self.style(), View { decimal: n.soft, ..View::default() }) {
                    Rich::Text(s) if !s.contains('⏨') => text(cut(&s, 14)),
                    r => r,
                }, Some(Err(e)) => text(self.t(error_name(&e))), None => Rich::Row(vec![]) }
        };
        Frame::Grid { look, title, heads: heads[shown_cols].to_vec(), rows: grid_rows, bottom }
    }

    /* ---------- OPTN ---------- */
    pub(crate) fn optn(&mut self) {
        // OPTN again: functions that only this program has
        if matches!(self.stack.last(), Some(Screen::Menu { items, .. }) if items.iter().any(|i| i.label == "Hyperbolic Func")) {
            self.stack.pop();
            return self.menu_grid("", [("GCD", "GCD("), ("LCM", "LCM("), ("Int", "Int("), ("Intg", "Intg("), ("÷R", "÷R"), ("PreAns", "PreAns")].map(|x| put(x.0, x.1)).into(), 1, 4);
        }
        if matches!(self.stack.last(), Some(Screen::Menu { .. } | Screen::Main { .. } | Screen::Lines { .. })) || self.error.is_some() {
            return;
        }
        let on_grid = matches!(self.stack.last(), Some(Screen::Grid(_)));
        let editing = matches!(self.stack.last(), Some(Screen::Grid(Grid { editing: true, .. })));
        let v = match self.app {
            App::Matrix => {
                let mut v = vec![item("Define Matrix", |c| c.define_matrix()), item("Edit Matrix", |c| c.edit_menu(true))];
                if on_grid {
                    v.push(item("Matrix Calc", |c| c.stack.clear()));
                    return self.with_extras(v, 1);
                }
                v.extend(["MatA", "MatB", "MatC", "MatD"].map(|n| half(n, n)));
                v.extend([put("MatAns", "MatAns"), put("Determinant", "Det("), put("Transposition", "Trn("), put("Identity", "Identity(")]);
                v
            }
            App::Vector => {
                let mut v = vec![item("Define Vector", |c| c.define_vector()), item("Edit Vector", |c| c.edit_menu(false))];
                if on_grid {
                    v.push(item("Vector Calc", |c| c.stack.clear()));
                    return self.with_extras(v, 1);
                }
                v.extend(["VctA", "VctB", "VctC", "VctD"].map(|n| half(n, n)));
                v.extend([put("VctAns", "VctAns"), put("Dot Product", "•"), put("Angle", "Angle("), put("Unit Vector", "UnitV(")]);
                v
            }
            App::Statistics => self.stat_menu(on_grid),
            App::Spreadsheet if editing => sheet_words(),
            App::Spreadsheet => vec![
                item("Fill Formula", |c| c.fill(true)), item("Fill Value", |c| c.fill(false)), item("Edit Cell", |c| c.edit_cell()), item("Free Space", |c| { let n = c.free_space(); let l = if c.set.arabic { vec![text(c.t("Free Space")), text(n.to_string())] } else { vec![text(format!("{n} Bytes Free"))] }; c.lines(l) }),
                item("Cut & Paste", |c| c.start_clip(true)), item("Copy & Paste", |c| c.start_clip(false)), item("Delete All", |c| c.cells.clear()), item("Recalculate", |c| c.recalculate()), gap(),
            ].into_iter().chain(sheet_words()).collect(),
            App::Complex => vec![put("Argument", "Arg("), put("Conjugate", "Conjg("), put("Real Part", "ReP("), put("Imaginary Part", "ImP("), put("▸r∠θ", "▸r∠θ"), put("▸a+bⅈ", "▸a+bi")],
            App::BaseN => {
                let mut v: Vec<Item> = ["Neg(", "Not(", "and", "or", "xor", "xnor"].map(|n| put(n.trim_end_matches('('), n)).into();
                v.extend([put("d", "base:d"), put("h", "base:h"), put("b", "base:b"), put("o", "base:o")]);
                v
            }
            _ => vec![],
        };
        let cols = if self.app == App::BaseN { 2 } else { 1 };
        self.with_extras(v, cols)
    }
    /// The functions every app has stand on a page of their own
    fn with_extras(&mut self, mut v: Vec<Item>, cols: usize) {
        if self.app != App::BaseN {
            v.push(gap());
            v.extend([
                item("Hyperbolic Func", |c| c.menu("", [("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh("), ("sinh⁻¹", "sinh⁻¹("), ("cosh⁻¹", "cosh⁻¹("), ("tanh⁻¹", "tanh⁻¹(")].map(|x| put(x.0, x.1)).into())),
                item("Angle Unit", |c| c.menu("", vec![half("°", "º"), half("ʳ", "ʳ"), half("ᵍ", "ᵍ")])),
                item("Engineer Symbol", |c| c.menu_grid("", data::ENG.iter().map(|x| { let t = format!("sym:{}", x.0); item(data::bold(x.0), move |c| c.put(&t)) }).collect(), 3, 4)),
            ]);
        }
        self.menu_grid("", v, cols, if cols == 2 { 3 } else { 4 })
    }

    /* ---------- Matrix and Vector ---------- */
    fn define_matrix(&mut self) {
        self.menu_grid("Define Matrix", ["A", "B", "C", "D"].map(|n| item(format!("Mat{n}"), move |c| c.new_matrix(n))).into(), 2, 4);
    }
    fn new_matrix(&mut self, n: &'static str) {
        self.menu(&format!("Mat{n}\nNumber of Rows?\n>Select 1~4"), (1..=4).map(|r| item(r.to_string(), move |c| c.menu(&format!("Mat{n}\nNumber of Columns?\n>Select 1~4"), (1..=4).map(|k| item(k.to_string(), move |c| {
            c.mats.insert(n.into(), vec![zeros(k); r]);
            c.grid(Table::Mat(n.into()));
        })).collect()))).collect());
    }
    fn define_vector(&mut self) {
        self.menu_grid("Define Vector", ["A", "B", "C", "D"].map(|n| item(format!("Vct{n}"), move |c| c.new_vector(n))).into(), 2, 4);
    }
    fn new_vector(&mut self, n: &'static str) {
        self.menu(&format!("Vct{n}\nDimension?\n>Select 2~3"), [("2", 2), ("3", 3)].map(|(l, d)| item(l, move |c| {
            c.vcts.insert(n.into(), zeros(d));
            c.grid(Table::Vct(n.into()));
        })).into());
    }
    fn edit_menu(&mut self, matrix: bool) {
        // one that has no size yet is defined first
        self.menu_grid(if matrix { "Edit Matrix" } else { "Edit Vector" }, ["A", "B", "C", "D"].map(|n| item(format!("{}{n}", if matrix { "Mat" } else { "Vct" }), move |c| match matrix {
            true if c.mats.contains_key(n) => c.grid(Table::Mat(n.into())),
            true => c.new_matrix(n),
            _ if c.vcts.contains_key(n) => c.grid(Table::Vct(n.into())),
            _ => c.new_vector(n),
        })).into(), 2, 4);
    }

    /* ---------- Statistics ---------- */
    fn make_stats(&self) -> Res<Stats> {
        let rows: Vec<_> = self.stat_rows.iter().map(|r| (r[0].v, r[1].v, if self.set.stat_freq { r[2].v } else { 1.0 })).collect();
        Stats::new(self.stat_kind, &rows)
    }
    fn stat_select(&mut self) {
        let names = std::iter::once("1-Variable").chain(REGRESSIONS).enumerate();
        self.menu("", names.map(|(i, n)| item(n, move |c| {
            c.stat_kind = i;
            c.stat_rows.clear();
            c.stats = None;
            c.stack.clear();
            c.grid(Table::Stat);
        })).collect());
    }
    pub(crate) fn stat_name(&self) -> &'static str {
        if self.stat_kind == 0 { "1-Variable" } else { REGRESSIONS[self.stat_kind - 1] }
    }
    fn stat_results(&mut self, regression: bool) {
        match self.make_stats() {
            Ok(s) => {
                let title = if regression { REGRESSIONS[s.kind - 1] } else { "" }.to_string();
                let rows = if regression { &s.reg } else { &s.values }.iter().map(|(k, v)| (k.to_string(), *v)).collect();
                self.stats = Some(s);
                self.stack.push(Screen::Values { title, rows, page: 0 });
            }
            Err(e) => self.soft_fail(e),
        }
    }
    fn stat_menu(&mut self, on_grid: bool) -> Vec<Item> {
        let two = self.stat_kind > 0;
        let mut v = vec![item("Select Type", |c| c.stat_select())];
        if on_grid {
            v.push(item("Editor", |c| c.menu("", vec![item("Insert Row", |c| c.insert_row()), item("Delete All", |c| { c.stat_rows.clear(); c.stats = None; c.select(0, 0) })])));
        }
        v.push(item(if two { "2-Variable Calc" } else { "1-Variable Calc" }, |c| c.stat_results(false)));
        if two {
            v.push(item("Regression Calc", |c| c.stat_results(true)));
        }
        if on_grid {
            v.push(item("Statistics Calc", |c| { c.stats = c.make_stats().ok(); c.stack.clear() }));
            return v;
        }
        v.push(item("Data", |c| c.grid(Table::Stat)));
        v.push(gap());
        let group = |title: &'static str, names: &'static [&'static str]| item(title, move |c| c.menu_grid("", names.iter().map(|n| { let t = format!("stat:{n}"); item(*n, move |c| c.put(&t)) }).collect(), 2, 4));
        v.push(group("Summation", if two { &["Σx", "Σx²", "Σy", "Σy²", "Σxy", "Σx³", "Σx²y", "Σx⁴"] } else { &["Σx", "Σx²"] }));
        v.push(group("Variable", if two { &["x̄", "σ²x", "σx", "s²x", "sx", "n", "ȳ", "σ²y", "σy", "s²y", "sy"] } else { &["x̄", "σ²x", "σx", "s²x", "sx", "n"] }));
        v.push(group("Min/Max", if two { &["min(x)", "max(x)", "min(y)", "max(y)"] } else { &["min(x)", "Q1", "Med", "Q3", "max(x)"] }));
        if two {
            let quad = self.stat_kind == 2;
            v.push(item("Regression", move |c| {
                let mut m = vec![put("a", "stat:a"), put("b", "stat:b"), if quad { put("c", "stat:c") } else { put("r", "stat:r") }, put("x̂", "est:x"), put("ŷ", "est:y")];
                if quad {
                    m.push(put("x̂₂", "est:x2"));
                }
                c.menu("", m)
            }));
        } else {
            v.push(item("Norm Dist", |c| c.menu_grid("", vec![put("P(", "P("), put("Q(", "Q("), put("R(", "R("), put("▸t", "est:t")], 2, 4)));
        }
        v
    }
    fn insert_row(&mut self) {
        if let Some(Screen::Grid(g)) = self.stack.last() {
            if g.r < self.stat_rows.len() && self.stat_rows.len() < 160 {
                self.stat_rows.insert(g.r, [Num::int(0), Num::int(0), Num::int(1)]);
                self.stats = None;
            }
        }
    }

    fn form(&mut self, look: Look, title: &str, names: &[&'static str], values: Vec<Num>, run: Run, back: Act) {
        self.grid(Table::Form { look, title: title.into(), names: names.to_vec(), values, run, back });
    }
    /* ---------- Table ---------- */
    fn table_value(&self, f: &[Node], x: &Num) -> Option<Num> {
        let mut env = self.env();
        env.vars.insert("x".into(), Val::R(x.clone()));
        evaluate(f, &mut env).and_then(Val::real).ok()
    }
    fn function_done(&mut self) {
        let Some(Screen::Function { second, ed }) = self.stack.pop() else { return };
        if second {
            self.gx = ed.root;
        } else {
            self.fx = ed.root;
            if self.set.table_g {
                return self.stack.push(Screen::Function { second: true, ed: Editor::with(&self.gx.clone()) });
            }
        }
        let run: Run = Rc::new(|c, v| {
            c.range = [v[0].clone(), v[1].clone(), v[2].clone()];
            if let Err(e) = c.build_table() {
                c.soft_fail(e);
            }
        });
        self.form(Look::Form, "Table Range", &["Start", "End", "Step"], self.range.to_vec(), run, act(|c| c.start(App::Table)));
    }
    fn build_table(&mut self) -> Res<()> {
        let [a, b, step] = &self.range;
        let n = ((b.v - a.v) / step.v + 1e-9).floor() + 1.0;
        if !(1.0..=if self.set.table_g { 30.0 } else { 45.0 }).contains(&n) {
            return Err(Err::Range);
        }
        let xs = (0..n as i64).map(|i| a.add(&Num::int(i).mul(step)?)).collect::<Res<Vec<_>>>()?;
        let mut cols = vec![xs.iter().map(|x| self.table_value(&self.fx, x)).collect()];
        if self.set.table_g && !self.gx.is_empty() {
            cols.push(xs.iter().map(|x| self.table_value(&self.gx, x)).collect());
        }
        self.grid(Table::Values { xs, cols });
        Ok(())
    }

    /* ---------- Equation, Inequality, Ratio ---------- */
    fn equation(&mut self) {
        self.menu("", vec![
            item("Simul Equation", |c| c.menu("Simul Equation\nNumber of Unknowns?\n>Select 2~4", unknown_items(|c, n| c.grid(Table::Linear(vec![zeros(n + 1); n]))))),
            item("Polynomial", |c| c.menu("Polynomial\nDegree?\n>Select 2~4", unknown_items(|c, n| {
                c.grid(Table::Coef { title: POLY[n - 2].into(), values: zeros(n + 1), run: Rc::new(|c, v| match s::polynomial(v) { Ok(p) => c.show_roots(p), Err(e) => c.soft_fail(e) }) })
            }))),
        ]);
    }
    fn show_roots(&mut self, p: s::Poly) {
        let title = format!("{}=0", POLY_SHORT[p.degree - 2]);
        let all = p.roots.len();
        let roots: Vec<_> = p.roots.into_iter().filter(|r| self.set.eq_complex || matches!(r, Val::R(_))).collect();
        let mut l: Vec<Answer> = roots.into_iter().enumerate().map(|(i, r)| {
            let name = if all > 1 { format!("ⅹ{}=", ["₁", "₂", "₃", "₄"][i]) } else { "ⅹ=".into() };
            Answer { head: vec![title.clone(), name], what: Found::Value(r) }
        }).collect();
        if l.is_empty() {
            l.push(Answer { head: vec![], what: Found::Message("No Real Roots") });
        }
        if let Some((x, y, min)) = p.vertex {
            let name = format!("{} y={}", self.t(if min { "Min of" } else { "Max of" }), POLY_SHORT[0]);
            for (n, v) in [("ⅹ=", x), ("y=", y)] {
                l.push(Answer { head: vec![name.clone(), n.into()], what: Found::Value(Val::R(v)) });
            }
        }
        self.answers(l);
    }
    fn inequality(&mut self) {
        self.menu("Polynomial\nDegree?\n>Select 2~4", unknown_items(|c, n| {
            c.menu("", [">", "<", "≥", "≤"].map(|op| {
                let title = format!("{}{op}0", POLY[n - 2]);
                item(format!("{}{op}0", POLY_SHORT[n - 2]), move |c| c.grid(Table::Coef { title: title.clone(), values: zeros(n + 1), run: Rc::new(move |c, v| {
                    match s::inequality(v, op) {
                        Err(e) => c.soft_fail(e),
                        Ok(r) if r.is_empty() => c.nothing("No Solution"),
                        Ok(r) if r == [(None, None)] => c.nothing("All Real Numbers"),
                        Ok(r) => c.answers(vec![Answer { head: vec![], what: Found::Ranges(r, op == "≥" || op == "≤") }]),
                    }
                }) }))
            }).into())
        }));
    }
    fn ratio(&mut self) {
        self.menu("", ["A:B=X:D", "A:B=C:X"].iter().enumerate().map(|(k, name)| item(*name, move |c| {
            let run: Run = Rc::new(move |c, v| {
                let x = if k == 0 { v[0].mul(&v[2]).and_then(|n| n.div(&v[1])) } else { v[1].mul(&v[2]).and_then(|n| n.div(&v[0])) };
                match x {
                    Ok(x) if !x.is_zero() => {
                        c.ans = Val::R(x.clone());
                        c.answers(vec![Answer { head: vec!["X=".into()], what: Found::Value(Val::R(x)) }]);
                    }
                    _ => c.soft_fail(Err::Math),
                }
            });
            c.form(Look::Ratio, name, &["A", "B", ["D", "C"][k]], vec![Num::int(1); 3], run, act(|c| c.ratio()));
        })).collect());
    }

    /* ---------- Spreadsheet A1:E45 ---------- */
    pub fn cell_value(&self, name: &str) -> Res<Num> {
        self.cell_inner(name, &RefCell::default(), &RefCell::default())
    }
    /// `busy` finds circular references; `done` keeps each cell from being computed twice
    fn cell_inner(&self, name: &str, busy: &RefCell<Vec<String>>, done: &RefCell<HashMap<String, Num>>) -> Res<Num> {
        if !name[1..].parse::<usize>().is_ok_and(|r| (1..=45).contains(&r)) {
            return Err(Err::Syntax);
        }
        let Some(cell) = self.cells.get(name) else { return Ok(Num::int(0)) };
        let stored = cell.value.clone().filter(|_| cell.formula.is_none() || !self.set.auto_calc);
        if let Some(v) = stored.or_else(|| done.borrow().get(name).cloned()) {
            return Ok(v);
        }
        if busy.borrow().iter().any(|b| b == name) {
            return Err(Err::Circular);
        }
        busy.borrow_mut().push(name.into());
        let look = |r: &str| self.cell_inner(r, busy, done);
        let mut env = self.env();
        env.cell = Some(&look);
        let v = evaluate(cell.formula.as_deref().unwrap_or(&[]), &mut env).and_then(Val::real);
        busy.borrow_mut().pop();
        let v = v?;
        done.borrow_mut().insert(name.into(), v.clone());
        Ok(v)
    }
    fn set_cell(&mut self, name: &str, nodes: &[Node]) -> Res<()> {
        let old = self.cells.remove(name);
        let new = if nodes.first().is_some_and(|n| n.is("=")) {
            self.cells.insert(name.into(), Cell { formula: Some(nodes[1..].to_vec()), value: None });
            self.cell_value(name)
        } else {
            self.eval_real(nodes)
        };
        let new = if new.is_ok() && self.free_space() < 0 { Err(Err::Memory) } else { new };
        match new {
            Ok(v) => {
                self.cells.entry(name.into()).or_insert(Cell { formula: None, value: None }).value = Some(v);
                Ok(())
            }
            Err(e) => {
                self.cells.remove(name);
                if let Some(o) = old {
                    self.cells.insert(name.into(), o);
                }
                Err(e)
            }
        }
    }
    fn recalculate(&mut self) {
        let auto = std::mem::replace(&mut self.set.auto_calc, true);
        let names: Vec<String> = self.cells.keys().cloned().collect();
        let values: Vec<_> = names.iter().map(|n| self.cell_value(n).ok()).collect();
        for (n, v) in names.iter().zip(values) {
            self.cells.get_mut(n).unwrap().value = v;
        }
        self.set.auto_calc = auto;
    }
    /// The memory of 1700 bytes: ten for a number, more for a formula
    fn free_space(&self) -> i64 {
        1700 - self.cells.values().map(|c| c.formula.as_ref().map_or(10, |f| 11 + f.len() as i64)).sum::<i64>()
    }
    fn edit_cell(&mut self) {
        let Some(Screen::Grid(g)) = self.stack.last_mut() else { return };
        let Some(cell) = self.cells.get(&cell_name(g.r, g.c)) else { return };
        let nodes = match (&cell.formula, &cell.value) {
            (Some(f), _) => [vec![tok("=")], f.clone()].concat(),
            (None, Some(v)) => typed(v.v).chars().map(|c| tok(if c == '-' { "neg".into() } else { c.to_string() }.as_str())).collect(),
            _ => return,
        };
        (g.ed, g.editing) = (Editor::with(&nodes), true);
    }
    fn grab(&mut self) {
        if let Some(Screen::Grid(g)) = self.stack.last_mut() {
            g.grab = Some((g.r, g.c));
        }
    }
    fn start_clip(&mut self, cut: bool) {
        if let Some(Screen::Grid(g)) = self.stack.last() {
            self.clip = self.cells.contains_key(&cell_name(g.r, g.c)).then_some((g.r, g.c, cut));
        }
    }
    fn paste(&mut self, from: (usize, usize), to: (usize, usize), cut: bool) -> Res<()> {
        let Some(src) = self.cells.get(&cell_name(from.0, from.1)).cloned() else { self.clip = None; return Ok(()) };
        if from == to {
            return Ok(());
        }
        let nodes = match &src.formula {
            // a cut formula keeps its references; a copied one moves them along
            Some(f) if cut => f.clone(),
            Some(f) => relocate(f, to.1 as i64 - from.1 as i64, to.0 as i64 - from.0 as i64)?,
            None => vec![],
        };
        if cut {
            self.cells.remove(&cell_name(from.0, from.1));
            self.clip = None;
        }
        let name = cell_name(to.0, to.1);
        if src.formula.is_some() {
            return self.set_cell(&name, &[vec![tok("=")], nodes].concat());
        }
        self.cells.insert(name, src);
        Ok(())
    }
    fn fill(&mut self, formula: bool) {
        let here = match self.stack.last() { Some(Screen::Grid(g)) => cell_name(g.r, g.c.min(4)), _ => "A1".into() };
        let range = Editor::with(&format!("{here}:{here}").chars().map(|c| tok(&c.to_string())).collect::<Vec<_>>());
        self.stack.push(Screen::Fill { formula, eds: [Editor::default(), range], at: 0, old: None });
    }
    fn fill_done(&mut self) {
        let Some(Screen::Fill { formula, eds, .. }) = self.stack.pop() else { return };
        let mut go = || -> Res<()> {
            let ((c1, r1), (c2, r2)) = range(&eds[1].root)?;
            let src = eds[0].root.strip_prefix(&[tok("=")][..]).unwrap_or(&eds[0].root);
            for c in c1..=c2 {
                for r in r1..=r2 {
                    let nodes = if formula { [vec![tok("=")], relocate(src, c as i64 - c1 as i64, r as i64 - r1 as i64)?].concat() } else { src.to_vec() };
                    self.set_cell(&cell_name(r, c), &nodes)?;
                }
            }
            Ok(())
        };
        if let Err(e) = go() {
            self.soft_fail(e);
        }
    }
}
/// The two corners of a range such as A1:B3
fn range(n: &[Node]) -> Res<((usize, usize), (usize, usize))> {
    let corner = |s: &str| -> Res<(usize, usize)> {
        let c = COLS.iter().position(|c| s.starts_with(c)).ok_or(Err::Range)?;
        let r: usize = s[1..].parse().map_err(|_| Err::Range)?;
        if (1..=45).contains(&r) { Ok((c, r - 1)) } else { Err(Err::Range) }
    };
    let s: String = n.iter().map(Node::text).collect();
    let (from, to) = s.split_once(':').ok_or(Err::Range)?;
    Ok((corner(from)?, corner(to)?))
}
fn unknown_items(f: fn(&mut Calc, usize)) -> Vec<Item> {
    (2..=4).map(|n| item(n.to_string(), move |c| f(c, n))).collect()
}
/// Shift relative cell references; $ keeps a column or row fixed
fn relocate(n: &[Node], dc: i64, dr: i64) -> Res<Vec<Node>> {
    let (mut out, mut i) = (vec![], 0);
    while i < n.len() {
        let mut j = i;
        let fixed_c = n[j].is("$");
        j += fixed_c as usize;
        if let Some(col) = n.get(j).and_then(|x| COLS.iter().position(|c| x.is(c))) {
            j += 1;
            let fixed_r = n.get(j).is_some_and(|x| x.is("$"));
            j += fixed_r as usize;
            let digits: String = n[j..].iter().take_while(|x| x.is_digit()).map(Node::text).collect();
            if !digits.is_empty() {
                let c = col as i64 + if fixed_c { 0 } else { dc };
                let r = digits.parse::<i64>().map_err(|_| Err::Syntax)? + if fixed_r { 0 } else { dr };
                if !(0..5).contains(&c) || !(1..=45).contains(&r) {
                    return Err(Err::Syntax);
                }
                if fixed_c {
                    out.push(tok("$"));
                }
                out.push(tok(COLS[c as usize]));
                if fixed_r {
                    out.push(tok("$"));
                }
                out.extend(r.to_string().chars().map(|c| tok(&c.to_string())));
                i = j + digits.len();
                continue;
            }
        }
        out.push(match &n[i] {
            Node::F(k, s) => Node::F(*k, s.iter().map(|s| relocate(s, dc, dr)).collect::<Res<_>>()?),
            t => t.clone(),
        });
        i += 1;
    }
    Ok(out)
}
/// What a formula of the spreadsheet can use
fn sheet_words() -> Vec<Item> {
    vec![put("$", "$"), item("Grab", |c| c.grab()), gap(), put("Min", "Min("), put("Max", "Max("), put("Mean", "Mean("), put("Sum", "Sum(")]
}
