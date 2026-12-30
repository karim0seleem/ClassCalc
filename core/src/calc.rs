//! Calculator state and key handling. The MENU apps are in modes.rs.
use crate::data;
use crate::display::*;
use crate::engine::*;
use crate::keys;
use crate::modes::Grid;
use crate::num::*;
use crate::solvers::Stats;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

pub type Act = Rc<dyn Fn(&mut Calc)>;
pub fn act(f: impl Fn(&mut Calc) + 'static) -> Act {
    Rc::new(f)
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum App {
    Calculate, Complex, BaseN, Matrix, Vector, Statistics, Spreadsheet, Table, Equation, Inequality, Ratio,
}
use App::*;
pub const APPS: [(App, &str); 11] = [(Calculate, "Calculate"), (Complex, "Complex"), (BaseN, "Base-N"), (Matrix, "Matrix"), (Vector, "Vector"), (Statistics, "Statistics"),
    (Spreadsheet, "Spreadsheet"), (Table, "Table"), (Equation, "Equation/Func"), (Inequality, "Inequality"), (Ratio, "Ratio")];

const ARABIC: &[(&str, &str)] = &[
    ("Calculate", "عمليات حسابية"), ("Complex", "الأعداد المركبة"), ("Base-N", "أنظمة الأعداد"), ("Matrix", "المصفوفات"), ("Vector", "المتجهات"), ("Statistics", "الإحصاء"),
    ("Spreadsheet", "جدول بيانات"), ("Table", "الجدول"), ("Equation/Func", "المعادلة/الدالة"), ("Inequality", "المتباينات"), ("Ratio", "التناسب"),
    ("Input/Output", "إدخال/إخراج"), ("MathI/MathO", "رياضي/رياضي"), ("MathI/DecimalO", "رياضي/عشري"), ("LineI/LineO", "خطي/خطي"), ("LineI/DecimalO", "خطي/عشري"),
    ("Angle Unit", "وحدة الزاوية"), ("Number Format", "صيغة الأرقام"), ("Engineer Symbol", "رمز هندسي"), ("Fraction Result", "نتيجة الكسر"),
    ("Frequency", "التكرار"), ("Complex Result", "نتائج مركبة"), ("Decimal Mark", "الفاصلة العشرية"), ("Digit Separator", "فاصل الخانات"),
    ("Contrast", "سطوع الشاشة"), ("Language", "اللغة"), ("Font Size", "حجم الخط"), ("Normal Font", "عادي"), ("Small Font", "صغير"), ("Auto Calc", "حساب تلقائي"), ("Auto Calculation", "حساب تلقائي"), ("Reset", "إعادة الضبط"), ("Show Cell", "عرض الخانة"), ("Formula", "الصيغة"), ("Value", "القيمة"),
    ("Degree", "درجة"), ("Radian", "راديان"), ("Gradian", "غراديان"), ("On", "تشغيل"), ("Off", "إيقاف"), ("Dot", "نقطة"), ("Comma", "فاصلة"),
    ("Reset OK?", "إعادة الضبط؟"), ("Reset!", "تمت إعادة الضبط"), ("Press [AC] key", "اضغط [AC]"), ("Setup Data", "إعدادات/بيانات"), ("Memory", "الذاكرة"), ("Initialize All", "كل شيء"), ("Yes", "نعم"),
    ("Math ERROR", "خطأ رياضي"), ("Syntax ERROR", "خطأ صياغة"), ("Argument ERROR", "خطأ في الفرضية"), ("Dimension ERROR", "خطأ في الأبعاد"), ("Variable ERROR", "خطأ في المتغير"), ("Range ERROR", "خطأ في المدى"),
    ("Cannot Solve", "الحل غير ممكن"), ("Stack ERROR", "خطأ تراكمي"), ("Time Out", "عملية غير منتهية"), ("Circular ERROR", "خطأ في الخانة"), ("Memory ERROR", "خطأ في الذاكرة"), ("Cancel", "إلغاء"), ("Goto", "انتقال"),
    ("No Solution", "لا يوجد حل"), ("Infinite Solution", "عدد لا نهائي من الحلول"), ("All Real Numbers", "كل الأعداد الحقيقية"), ("Min of", "صغرى"), ("Max of", "عظمى"),
    ("Hyperbolic Func", "دوال زائدية"), ("Define Matrix", "تحديد مصفوفة"), ("Edit Matrix", "تعديل مصفوفة"), ("Determinant", "محدد"), ("Transposition", "منقول"), ("Identity", "مصفوفة الوحدة"),
    ("Define Vector", "تحديد متجه"), ("Edit Vector", "تعديل متجه"), ("Dot Product", "ضرب قياسي"), ("Angle", "زاوية"), ("Unit Vector", "متجه الوحدة"), ("Number of Rows?", "عدد الصفوف؟"), ("Number of Columns?", "عدد الأعمدة؟"), ("Matrix Calc", "حساب المصفوفات"), ("Vector Calc", "حساب المتجهات"), ("Statistics Calc", "حساب إحصائي"), ("Dimension?", "الأبعاد؟"),
    ("Argument", "سعة العدد"), ("Conjugate", "المرافق"), ("Real Part", "الجزء الحقيقي"), ("Imaginary Part", "الجزء التخيلي"),
    ("Select Type", "اختيار النوع"), ("Editor", "تعديل"), ("Insert Row", "إدراج صف"), ("Data", "البيانات"), ("Delete All", "حذف الكل"), ("1-Variable", "متغير واحد"), ("1-Variable Calc", "حساب متغير واحد"), ("2-Variable Calc", "حساب متغيرين"), ("Regression Calc", "حساب الانحدار"),
    ("Summation", "المجموع"), ("Variable", "المتغير"), ("Min/Max", "الأصغر/الأعظم"), ("Regression", "الانحدار"), ("Norm Dist", "التوزيع الطبيعي"),
    ("Fill Formula", "تعبئة الصيغة"), ("Fill Value", "تعبئة القيمة"), ("Edit Cell", "تعديل الخانة"), ("Free Space", "حيز خالي"), ("Cut & Paste", "قص و لصق"), ("Copy & Paste", "نسخ و لصق"), ("Recalculate", "إعادة الحساب"), ("Grab", "استخراج"), ("Range", "المدى"),
    ("Simul Equation", "نظم المعادلات"), ("Polynomial", "كثيرات الحدود"), ("Number of Unknowns?", "عدد المجاهيل؟"), ("Polynomial Degree?", "درجة كثيرة الحدود؟"),
    ("Table Range", "مدى الجدول"), ("Start", "البداية"), ("End", "النهاية"), ("Step", "الخطوة"),
    ("Universal", "عالمية"), ("Electromagnetic", "كهرومغناطيسية"), ("Atomic&Nuclear", "ذرية و نووية"), ("Physico-Chem", "فيزيائي-كيميائي"), ("Adopted Values", "قيم معتمدة"), ("Other", "قيم أخرى"),
    ("Length", "الطول"), ("Area", "المساحة"), ("Volume", "الحجم"), ("Mass", "الكتلة"), ("Velocity", "السرعة"), ("Pressure", "الضغط"), ("Energy", "الطاقة"), ("Power", "القدرة"), ("Temperature", "درجة الحرارة"),
    ("QR is not available", "رمز QR غير متاح"),
];

#[derive(Clone)]
pub enum Shown {
    Value(Val),
    Base(i64),
}
#[derive(Clone)]
pub struct Outcome {
    pub shown: Shown,
    pub pair: Option<[(&'static str, Num); 2]>,
    pub remainder: Option<(i64, i64)>,
}
pub struct Item {
    pub label: String,
    /// two of these share a line in a menu with one column
    pub half: bool,
    pub run: Act,
}
pub fn item(label: impl Into<String>, f: impl Fn(&mut Calc) + 'static) -> Item {
    Item { label: label.into(), half: false, run: act(f) }
}
/// Makes the next item of a menu start a new page
pub fn gap() -> Item {
    item("", |_| {})
}
/// Where an item of a menu stands
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub page: usize,
    /// number of the item on its page, which gives the key that picks it
    pub n: usize,
    pub row: usize,
    pub col: usize,
    pub cols: usize,
}
/// `rows` is the number of lines left for the items on each page
fn places(items: &[Item], cols: usize, rows: usize) -> Vec<Option<Place>> {
    let (mut page, mut n, mut row, mut col, mut half) = (0, 0, 0, 0, false);
    items.iter().map(|it| {
        if it.label.is_empty() {
            if n > 0 {
                (page, n, row, col) = (page + 1, 0, 0, 0);
            }
            return None;
        }
        let across = if it.half { 2 } else { cols };
        if col >= across || (col > 0 && it.half != half) {
            (row, col) = (row + 1, 0);
        }
        if row >= rows {
            (page, n, row, col) = (page + 1, 0, 0, 0);
        }
        half = it.half;
        let p = Place { page, n, row, col, cols: across };
        (n, col) = (n + 1, col + 1);
        Some(p)
    }).collect()
}
fn menu_places(title: &str, items: &[Item], cols: usize, rows: usize) -> Vec<Option<Place>> {
    places(items, cols, rows - title.lines().filter(|l| !l.is_empty()).count())
}
/// One answer of an equation or inequality; = goes on to the next one
#[derive(Clone)]
pub struct Answer {
    /// lines at the top
    pub head: Vec<String>,
    pub what: Found,
}
#[derive(Clone)]
pub enum Found {
    Value(Val),
    Message(&'static str),
    /// ranges of x, and whether the ends belong to them
    Ranges(Vec<(Option<Num>, Option<Num>)>, bool),
}
pub enum Screen {
    /// lines of the title stand above the items; a line starting with ">" is the last one
    Menu { title: String, items: Vec<Item>, cols: usize, rows: usize, page: usize },
    Lines { lines: Vec<Rich>, at: usize },
    /// what SOLVE found; `done` is false when the search can go on
    Solved { target: String, diff: f64, done: bool },
    /// two columns with the values of the letters
    Memory,
    Answers { list: Vec<Answer>, at: usize, decimal: bool, /// moves a wide answer
        shift: usize },
    /// names and values, six on a page
    Values { title: String, rows: Vec<(String, f64)>, page: usize },
    /// a question answered with = or AC
    Confirm { what: &'static str, then: Act },
    Done { what: &'static str },
    /// an error in an app; the cursor keys and AC go back to it
    Fault(&'static str),
    /// the values of the letters of an expression, one at a time
    Ask { names: Vec<String>, at: usize, ed: Editor, then: Act },
    Grid(Grid),
    Function { second: bool, ed: Editor },
    /// `old` is what a line held before it was opened for typing
    Fill { formula: bool, eds: [Editor; 2], at: usize, old: Option<Editor> },
    Main { sel: usize },
}
/// Everything the window needs to draw the LCD
pub enum Frame {
    Off,
    /// `line`: the result stands on the line below; `hint`: words at the bottom of an empty screen
    Calc { expr: Rich, result: Option<Rich>, tag: &'static str, line: bool, hint: Vec<String> },
    /// message, a second line, keys and what they do, last line
    Notice { message: String, sub: String, keys: Vec<(&'static str, String)>, foot: String },
    Menu { heads: Vec<String>, foot: String, /// index, key to press, label, place
        items: Vec<(usize, String, String, Place)>, small: bool, page: usize, pages: usize },
    Lines { lines: Vec<Rich>, up: bool, down: bool },
    /// `list` has the ends of the ranges one by one, for an answer too long for a line
    Answer { head: Vec<Rich>, value: Rich, list: Vec<(String, Rich)>, decimal: bool, shift: usize },
    Values { title: String, rows: Vec<(String, String)>, page: usize, pages: usize },
    Memory(Vec<(&'static str, Rich)>),
    Ask { expr: Rich, name: String, input: Rich, typing: bool },
    Grid { look: Look, title: String, heads: Vec<String>, rows: Vec<GridRow>, bottom: Rich },
    /// name, value, chosen
    Fill { title: String, rows: Vec<(String, Rich, bool)> },
    Main { sel: usize, first: usize, name: String },
}
/// How a table is drawn
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    Columns, Matrix, Sheet, Polynomial, Linear, Form, Ratio,
}
pub struct GridRow {
    pub label: String,
    /// row, column, text, selected
    pub cells: Vec<(usize, usize, String, bool)>,
}

pub struct Calc {
    pub set: Settings,
    pub app: App,
    pub shift: bool,
    pub alpha: bool,
    pub sto: bool,
    pub off: bool,
    pub ed: Editor,
    pub result: Option<Outcome>,
    pub error: Option<String>,
    pub view: View,
    pub stack: Vec<Screen>,
    pub base: Base,
    pub(crate) note: String,
    history: Vec<(Vec<Node>, Outcome)>,
    hist: Option<usize>,
    /// next statement of a multi-statement line
    multi: usize,
    /// the statement whose result is shown
    part: usize,
    pub ans: Val,
    pub(crate) pre_ans: Val,
    /// The variable in front when CALC or SOLVE went on
    asked: String,
    /// the line calculated last: an arrow on an empty line brings it back
    last: Vec<Node>,
    /// the result is from CALC, so = asks for the values again
    again: bool,
    pub(crate) base_ans: i64,
    pub vars: HashMap<String, Val>,
    pub mats: BTreeMap<String, Vec<Vec<Num>>>,
    pub vcts: BTreeMap<String, Vec<Num>>,
    pub stats: Option<Stats>,
    pub(crate) stat_kind: usize,
    pub(crate) stat_rows: Vec<[Num; 3]>,
    pub(crate) cells: HashMap<String, crate::modes::Cell>,
    /// cell being cut or copied: row, column, cut
    pub(crate) clip: Option<(usize, usize, bool)>,
    pub(crate) fx: Vec<Node>,
    pub(crate) gx: Vec<Node>,
    pub(crate) range: [Num; 3],
}
impl Default for Calc {
    fn default() -> Self {
        let zero = || Val::R(Num::int(0));
        Calc { set: Settings::default(), app: Calculate, shift: false, alpha: false, sto: false, off: false, ed: Editor::default(), result: None, error: None, view: View::default(), stack: vec![],
            base: Base::Dec, note: String::new(), history: vec![], hist: None, multi: 0, part: 0, ans: zero(), pre_ans: zero(), asked: String::new(), last: vec![], again: false, base_ans: 0, vars: HashMap::new(), mats: BTreeMap::new(), vcts: BTreeMap::new(),
            stats: None, stat_kind: 0, stat_rows: vec![], cells: HashMap::new(), clip: None, fx: vec![], gx: vec![], range: [Num::int(1), Num::int(5), Num::int(1)] }
    }
}
fn count(n: &[Node]) -> usize {
    n.iter().map(|n| if let Node::F(_, s) = n { 1 + s.iter().map(|s| count(s)).sum::<usize>() } else { 1 }).sum()
}
/// Type one action into an editor. Returns false if it is not an editing action.
/// `line`: one-line notation, where ) closes a function made from a template
pub fn type_into(ed: &mut Editor, a: &str, line: bool) -> bool {
    match a {
        "frac" | "+" | "−" | "×" | "÷" | ")" | "," | "=" | ":" | "²" | "³" if line && ed.line_sign(a) => {}
        ")" | "," if line && ed.close(a) => {}
        "del" => ed.delete(),
        "undo" => ed.undo(),
        "ins" => if line || ed.overwrite || ed.followed() { ed.overwrite = !ed.overwrite },
        "left" => ed.step(false),
        "right" => ed.step(true),
        "up" => { ed.vertical(false); }
        "down" => { ed.vertical(true); }
        _ if keys::is_command(a) => return false,
        _ if count(&ed.root) >= 199 => {} // line is full
        _ => match keys::template_for(a) {
            Some((k, take)) => ed.template(k, take),
            None => ed.insert(a),
        },
    }
    true
}
pub fn error_name(e: &Err) -> &'static str {
    match e {
        Err::Math => "Math ERROR",
        Err::Syntax => "Syntax ERROR",
        Err::Argument => "Argument ERROR",
        Err::Dimension => "Dimension ERROR",
        Err::Variable => "Variable ERROR",
        Err::Timeout => "Time Out",
        Err::Range => "Range ERROR",
        Err::Memory => "Memory ERROR",
        Err::Circular => "Circular ERROR",
        Err::Stack => "Stack ERROR",
        Err::CantSolve => "Cannot Solve",
    }
}
const OPERATORS: [&str; 12] = ["+", "−", "×", "÷", "²", "³", "⁻¹", "!", "pow", "%", "nPr", "nCr"];

/// The variable y leans, unlike the unknown y of an equation
fn italic(n: &str) -> &str {
    if n == "y" { "𝑦" } else { n }
}
impl Calc {
    pub fn t(&self, s: &str) -> String {
        if !self.set.arabic {
            return s.to_string();
        }
        let find = |s: &str| ARABIC.iter().find(|x| x.0 == s).map(|x| x.1);
        if let Some(q) = s.strip_suffix('?').filter(|_| find(s).is_none()) {
            return find(q).map_or(s.to_string(), |q| format!("{q}؟"));
        }
        match s.split_once("Select ").filter(|_| find(s).is_none()) {
            Some((a, b)) => format!("{a}اختر {b}"),
            None => find(s).unwrap_or(s).to_string(),
        }
    }
    pub fn fail(&mut self, e: Err) {
        self.error = Some(error_name(&e).to_string());
    }
    /// Error shown on top of an app screen, which stays open below it
    pub fn soft_fail(&mut self, e: Err) {
        self.stack.push(Screen::Fault(error_name(&e)));
    }
    pub fn message(&mut self, s: &str) {
        let s = self.t(s);
        self.lines(vec![text(s)]);
    }
    pub(crate) fn answers(&mut self, list: Vec<Answer>) {
        self.stack.push(Screen::Answers { list, at: 0, decimal: !self.set.exact_out, shift: 0 });
    }
    /// One line of typing instead of textbook form: a setting, and the rule in some apps
    pub(crate) fn line_form(&self) -> bool {
        !self.set.math_in || matches!(self.app, BaseN | Matrix | Vector | Statistics | Spreadsheet)
    }
    /// The settings used to write results
    pub(crate) fn style(&self) -> Settings {
        Settings { math_in: !self.line_form(), ..self.set }
    }
    pub fn lines(&mut self, lines: Vec<Rich>) {
        self.stack.push(Screen::Lines { lines, at: 0 });
    }
    pub fn menu(&mut self, title: &str, items: Vec<Item>) {
        // short labels go in two columns; decided on the English text so key steps match in both languages
        let short = items.iter().all(|i| i.label.chars().count() <= 7);
        let cols = if items.len() > 4 && short { 2 } else { 1 };
        self.menu_grid(title, items, cols, 4);
    }
    pub fn menu_grid(&mut self, title: &str, items: Vec<Item>, cols: usize, rows: usize) {
        self.stack.push(Screen::Menu { title: title.into(), items, cols, rows, page: 0 });
    }
    pub fn show(&self, v: &Val) -> Rich {
        value(v, &self.style(), View::default(), self.set.polar)
    }
    /// A variable on one line; a fraction only when it was typed as one. A list has room for ten signs.
    fn listed(&self, v: &Val, list: bool) -> Rich {
        let one = |n: &Num, room: usize| {
            let show = |decimal: bool| one_line(&real(n, &self.set, View { decimal, ..View::default() }));
            // π and a sum of two roots are always decimals here
            let e = n.e.as_deref().unwrap_or(&[]);
            let s = show(n.soft || e.iter().any(|t| t.p != 0) || e.iter().filter(|t| t.r > 1).count() > 1);
            if !list { s } else if s.contains(['⌟', '√']) && s.chars().count() > room { cut(&show(true), room) } else { cut(&s, room) }
        };
        text(match v {
            Val::R(n) => one(n, 10),
            Val::C(re, im) if !self.set.polar => {
                let re = if re.is_zero() { String::new() } else { one(re, 6) };
                let sign = if im.v < 0.0 { if re.is_empty() { "-" } else { "−" } } else if re.is_empty() { "" } else { "+" };
                let im = if im.v.abs() == 1.0 { String::new() } else { one(&im.abs(), 6 - sign.chars().count()) };
                format!("{re}{sign}{im}ⅈ")
            }
            v => return self.show(v),
        })
    }
    pub fn show_num(&self, n: &Num) -> Rich {
        real(n, &self.style(), View::default())
    }
    pub fn show_f(&self, v: f64) -> Rich {
        Num::from_f(v).map_or(text("ERROR"), |n| self.show_num(&n))
    }

    /* ---------- evaluating ---------- */
    pub(crate) fn env(&self) -> Env<'_> {
        let (fix, sci) = match self.set.fmt { Fmt::Fix(n) => (Some(n), None), Fmt::Sci(n) => (None, Some(n)), _ => (None, None) };
        Env { angle: self.set.angle, vars: self.vars.clone(), ans: self.ans.clone(), pre_ans: self.pre_ans.clone(), complex: self.app == Complex, line: self.line_form(),
            mats: self.mats.iter().map(|(k, v)| (k.clone(), v.clone())).collect(), vcts: self.vcts.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            stats: self.stats.as_ref().filter(|_| self.app == Statistics), fix, sci, ..Env::default() }
    }
    pub(crate) fn eval(&self, n: &[Node]) -> Res<Val> {
        evaluate(n, &mut self.env())
    }
    pub(crate) fn eval_real(&self, n: &[Node]) -> Res<Num> {
        self.eval(n)?.real()
    }
    fn clear_result(&mut self) {
        self.result = None;
        self.view = View::default();
        self.multi = 0;
        self.again = false;
    }
    /// Start a clean line
    pub(crate) fn clear_line(&mut self) {
        self.ed = Editor::default();
        self.clear_result();
        self.error = None;
        self.hist = None;
    }
    fn execute(&mut self) {
        if self.ed.is_empty() {
            return;
        }
        self.last = self.ed.root.clone();
        match self.run() {
            Ok(out) => {
                self.view = View::default();
                if self.history.last().map_or(true, |h| h.0 != self.ed.root) {
                    self.history.push((self.ed.root.clone(), out.clone()));
                    if self.history.len() > 50 {
                        self.history.remove(0);
                    }
                }
                self.result = Some(out);
                self.view.dms = sexagesimal(&self.ed.root);
                self.hist = None;
                self.show_list();
            }
            Err(e) => self.fail(e),
        }
    }
    /// Matrix and vector results open in the table, where each element can be selected
    fn show_list(&mut self) {
        match self.shown_value() {
            Some(Val::M(_)) => self.grid(crate::modes::Table::Mat("Ans".into())),
            Some(Val::V(_)) => self.grid(crate::modes::Table::Vct("Ans".into())),
            _ => {}
        }
    }
    fn run(&mut self) -> Res<Outcome> {
        if self.app == BaseN {
            self.base_ans = evaluate_base(&self.ed.root, self.base, self.base_ans)?;
            return Ok(Outcome { shown: Shown::Base(self.base_ans), pair: None, remainder: None });
        }
        let root = self.ed.root.clone();
        let parts: Vec<&[Node]> = root.split(|n| n.is(":")).collect();
        let part = parts[self.multi % parts.len()];
        let mut env = self.env();
        let sides: Vec<&[Node]> = part.split(|n| n.is("=")).collect();
        let v = match sides[..] {
            [e] => evaluate(e, &mut env)?,
            _ => return Err(Err::Syntax), // equations are for CALC and SOLVE
        };
        let (pair, remainder, vars) = (env.pair, env.remainder, env.vars);
        if pair.is_some() {
            self.vars = vars; // Pol and Rec store into x and y
        }
        (self.part, self.multi) = (self.multi, (self.multi + 1) % parts.len());
        self.remember_answer(&v);
        Ok(Outcome { shown: Shown::Value(v), pair, remainder })
    }
    fn remember_answer(&mut self, v: &Val) {
        match v {
            Val::M(m) => { self.mats.insert("Ans".into(), m.clone()); }
            Val::V(m) => { self.vcts.insert("Ans".into(), m.clone()); }
            _ => self.pre_ans = std::mem::replace(&mut self.ans, v.clone()),
        }
    }
    fn shown_outcome(&self) -> Option<Outcome> {
        (!self.ed.is_empty()).then(|| Outcome { shown: Shown::Value(self.ans.clone()), pair: None, remainder: None })
    }
    fn shown_value(&self) -> Option<Val> {
        match &self.result.as_ref()?.shown {
            Shown::Value(v) => Some(v.clone()),
            Shown::Base(n) => Some(Val::R(Num::int(*n))),
        }
    }

    /* ---------- CALC and SOLVE ---------- */
    pub(crate) fn var(&self, n: &str) -> Val {
        self.vars.get(n).cloned().unwrap_or(Val::R(Num::int(0)))
    }
    /// Ask for each variable in turn, then continue. = stores what was typed and moves to the next; = with nothing typed goes on.
    fn ask_all(&mut self, names: Vec<String>, then: Act) {
        if names.is_empty() {
            return then(self);
        }
        self.last = self.ed.root.clone();
        self.stack.push(Screen::Ask { names, at: 0, ed: Editor::default(), then });
    }
    fn calc_key(&mut self) {
        let body = self.ed.root.clone();
        if body.is_empty() || self.app == BaseN {
            return;
        }
        // A=B+C : evaluate the right side into A
        let assigns = body.len() > 2 && body[1].is("=") && VARS.contains(&body[0].text());
        let (target, expr) = if assigns { (Some(body[0].text().to_string()), body[2..].to_vec()) } else { (None, body) };
        self.clear_result();
        self.ask_all(variables(&expr), act(move |c| match c.eval(&expr) {
            Ok(v) => {
                if let Some(t) = &target {
                    c.vars.insert(t.clone(), v.clone());
                }
                c.remember_answer(&v);
                c.result = Some(Outcome { shown: Shown::Value(v), pair: None, remainder: None });
                c.again = true;
                c.show_list();
            }
            Err(e) => c.fail(e),
        }));
    }
    fn solve_key(&mut self) {
        let body = self.ed.root.clone();
        if body.is_empty() || matches!(self.app, BaseN | Complex | Matrix | Vector) {
            return;
        }
        let names = variables(&body);
        if names.is_empty() {
            return self.fail(Err::Variable);
        }
        self.clear_result();
        // the unknown is the variable that is in front when = is pressed
        self.ask_all(names, act(|c| c.search(c.asked.clone(), None)));
    }
    /// Look for the unknown, from its value or from where the last search stopped
    fn search(&mut self, target: String, from: Option<f64>) {
        // the solver varies x, so swap the unknown with x
        let body = swap(&self.ed.root, &target);
        let sides: Vec<&[Node]> = body.split(|n| n.is("=")).collect();
        if sides.len() > 2 {
            return self.fail(Err::Syntax);
        }
        let guess = self.var(&target);
        let mut env = self.env();
        env.vars.insert(target.clone(), self.var("x"));
        env.vars.insert("x".into(), guess.clone());
        let found = guess.real().and_then(|g| solve(sides[0], sides.get(1).copied(), &mut env, from.unwrap_or(g.v)));
        drop(env);
        match found.and_then(|(x, diff, done)| Ok((Num::from_f(x)?, diff, done))) {
            Ok((n, diff, done)) => {
                self.vars.insert(target.clone(), Val::R(n.clone()));
                self.remember_answer(&Val::R(n));
                self.stack.push(Screen::Solved { target, diff, done });
            }
            Err(e) => self.fail(e),
        }
    }
    fn solved_lines(&self, target: &str, diff: f64, done: bool) -> Vec<Rich> {
        let num = |v: &Val| match v { Val::R(n) => real(n, &self.set, View { decimal: true, ..View::default() }), v => self.show(v) };
        // beside a power of ten there is room for seven digits
        let short = |r: Rich| { let s = r.plain(); match s.split_once('⏨') { Some((_, e)) => text(cut(&s, 10 + e.trim_start_matches('⁻').chars().count())), None => r } };
        vec![if done { expression(&self.ed.root, None, self.line_form()) } else { text("Continue:[=]") },
            Rich::Row(vec![text(format!("{}= ", italic(target))), short(num(&self.var(target)))]), Rich::Row(vec![text("L−R= "), short(self.show_f(diff))])]
    }
    /// Keys while the answer of SOLVE is shown
    fn solved_key(&mut self, a: &str) {
        let Some(Screen::Solved { target, done, .. }) = self.stack.last() else { return };
        let (target, done) = (target.clone(), *done);
        match a {
            "eq" if !done => {
                self.stack.pop();
                let from = self.var(&target).real().map_or(0.0, |n| n.v);
                self.search(target, Some(from));
            }
            // once more, with the same unknown in front
            "eq" | "solve" | "calc" => {
                self.stack.pop();
                if a == "calc" { self.calc_key() } else { self.solve_key() }
                if let Some(Screen::Ask { names, at, .. }) = self.stack.last_mut() {
                    *at = names.iter().position(|n| *n == target).unwrap_or(0);
                }
            }
            // the arrows go back to the equation: the left one to its end, the right one to its start
            "left" | "right" => { self.stack.pop(); self.ed.go(a == "left"); }
            "ac" => { self.stack.pop(); self.clear_line(); }
            "up" | "down" | "del" | "ins" | "undo" | "°" => {}
            _ if keys::is_command(a) => {}
            _ => {
                // from here on it is as after any result
                self.stack.pop();
                self.result = self.shown_outcome();
                self.line_key(a);
            }
        }
    }

    /* ---------- keys ---------- */
    pub fn press(&mut self, id: &str) {
        let Some(key) = keys::key(id) else { return };
        if id == "on" {
            self.off = false;
            self.reset_input();
            return;
        }
        if self.off {
            return;
        }
        if id == "shift" || id == "alpha" {
            let (s, a) = (id == "shift" && !self.shift, id == "alpha" && !self.alpha);
            (self.shift, self.alpha) = (s, a);
            return;
        }
        let mut a = if self.shift { key.shift.0 } else if self.alpha { key.alpha.0 } else { key.main }.to_string();
        let plain = !self.shift;
        (self.shift, self.alpha) = (false, false);
        self.note.clear();
        if std::mem::take(&mut self.sto) {
            if let Some(n) = keys::letter(id) {
                return self.store(n);
            }
            if id == "ac" {
                return;
            }
        }
        if a == "engback" && self.app == Complex && self.result.is_none() {
            a = "∠".into();
        }
        if a == "eng" && self.app == Complex {
            a = "i".into();
        }
        if self.app == BaseN && self.stack.is_empty() && plain {
            let base = match id { "square" => Some(Base::Dec), "powk" => Some(Base::Hex), "logk" => Some(Base::Bin), "ln" => Some(Base::Oct), _ => None };
            if let Some(b) = base {
                self.base = b;
                if let Some(Outcome { shown: Shown::Base(n), .. }) = self.result {
                    if let Err(e) = b.check(n) {
                        self.fail(e);
                    }
                }
                return;
            }
            if let Some(l) = keys::letter(id).filter(|l| "ABCDEF".contains(l)) {
                a = format!("hex:{l}");
            }
        }
        if !a.is_empty() {
            self.dispatch(&a);
        }
    }
    fn reset_input(&mut self) {
        self.stack.clear();
        self.clear_line();
        (self.shift, self.alpha, self.sto) = (false, false, false);
        self.note.clear();
    }
    pub fn dispatch(&mut self, a: &str) {
        match a {
            "off" => { self.reset_input(); self.off = true; }
            "menu" => {
                self.stack.clear();
                self.error = None;
                self.stack.push(Screen::Main { sel: APPS.iter().position(|x| x.0 == self.app).unwrap_or(0) });
            }
            "setup" => self.setup_menu(),
            "reset" => self.reset_menu(),
            "optn" => self.optn(),
            "qr" => self.message("QR is not available"),
            "const" => self.const_menu(),
            "conv" => self.conv_menu(),
            "sto" => self.sto = self.stack.is_empty() && self.error.is_none(),
            "recall" => self.stack.push(Screen::Memory),
            _ if self.stack.is_empty() => self.line_key(a),
            _ => self.screen_key(a),
        }
    }
    /// Insert a token picked from a menu into whatever is being edited
    pub fn put(&mut self, t: &str) {
        self.dispatch(t);
    }
    fn store(&mut self, name: &str) {
        if !self.ed.is_empty() && self.result.is_none() {
            self.execute();
        }
        if self.error.is_some() {
            return;
        }
        let v = self.shown_value().unwrap_or(self.ans.clone());
        if !v.is_list() {
            self.vars.insert(name.into(), v);
            self.note = format!("→{name}");
            if self.result.is_none() {
                self.result = self.shown_outcome();
            }
        }
    }
    /// Keys on the ordinary calculation line
    pub(crate) fn line_key(&mut self, a: &str) {
        if self.error.is_some() {
            match a {
                "ac" => self.clear_line(),
                "left" | "right" => { self.error = None; self.clear_result(); self.ed.go(true); }
                _ => {}
            }
            return;
        }
        match a {
            "ac" => {
                // keep the cleared line for UNDO
                let mut ed = std::mem::take(&mut self.ed);
                self.clear_line();
                if !ed.is_empty() {
                    ed.clear();
                }
                self.ed = ed;
                return;
            }
            "eq" if self.again && self.result.is_some() => return self.calc_key(),
            "eq" => return self.execute(),
            "approx" => {
                self.execute();
                self.view.decimal = true;
                return;
            }
            "calc" => return self.calc_key(),
            "solve" => return self.solve_key(),
            "mplus" | "mminus" => {
                if self.ed.is_empty() {
                    return;
                }
                self.execute();
                let Some(v) = self.shown_value().filter(|v| !v.is_list() && self.error.is_none()) else { return };
                let mut env = Env { ans: v, vars: self.vars.clone(), ..Env::default() };
                match evaluate(&[tok("M"), tok(if a == "mplus" { "+" } else { "−" }), tok("Ans")], &mut env) {
                    Ok(m) => {
                        self.vars.insert("M".into(), m);
                        self.note = if a == "mplus" { "M+" } else { "M−" }.into();
                    }
                    Err(e) => self.fail(e),
                }
                return;
            }
            _ => {}
        }
        if self.result.is_some() {
            let v = self.shown_value().filter(|_| self.app != BaseN);
            match a {
                "sd" => { self.view = View { decimal: !self.view.decimal && self.view == View::default(), ..View::default() }; return; }
                "°" => { self.view = View { dms: !self.view.dms && matches!(v, Some(Val::R(_))), ..View::default() }; return; }
                "mixconv" => { self.set.mixed = !self.set.mixed; self.view = View::default(); return; }
                "eng" | "engback" => {
                    if let Some(Val::R(n)) = v.filter(|v| *v != Val::R(Num::int(0))) {
                        let e = self.view.eng.map_or(eng_exponent(n.v), |e| e + if a == "eng" { -3 } else { 3 });
                        self.view = View { eng: Some(e.clamp(-99, 99)), ..View::default() };
                    }
                    return;
                }
                "factor" => {
                    match v {
                        Some(Val::R(n)) if prime_factors(n.v).is_some() => self.view = View { factor: !self.view.factor, ..View::default() },
                        _ => self.fail(Err::Math),
                    }
                    return;
                }
                "left" | "right" => { self.ed.go(a == "left"); self.clear_result(); return; }
                "up" | "down" => {
                    let i = self.hist.unwrap_or(self.history.len().saturating_sub(1));
                    let j = if a == "up" { i.checked_sub(1) } else { Some(i + 1) };
                    if let Some(j) = j.filter(|j| *j < self.history.len()) {
                        self.recall(j);
                    }
                    return;
                }
                "del" | "ins" => { self.clear_result(); self.ed.go(true); return; }
                "undo" => { self.clear_result(); return; }
                _ if keys::is_command(a) => return,
                _ => {
                    // a new keystroke starts a new line; operators continue from Ans
                    self.clear_line();
                    let list = v.as_ref().map(|v| match v { Val::M(_) => "MatAns", Val::V(_) => "VctAns", _ => "Ans" }).unwrap_or("Ans");
                    if OPERATORS.contains(&a) || a == "frac" || a.starts_with(['▸', '∠']) || a.starts_with("conv:") || a.starts_with("sym:") {
                        if a != "frac" {
                            self.ed.insert(list);
                        }
                    }
                }
            }
        } else if self.ed.is_empty() {
            if a == "up" && !self.history.is_empty() {
                return self.recall(self.history.len() - 1);
            }
            if (a == "left" || a == "right") && !self.last.is_empty() {
                self.ed = Editor::with(&self.last);
                self.ed.go(a == "left");
                return;
            }
            if OPERATORS[..4].contains(&a) && a != "−" {
                self.ed.insert("Ans");
            }
        }
        let line = self.line_form();
        type_into(&mut self.ed, a, line);
    }
    fn recall(&mut self, i: usize) {
        let (n, out) = self.history[i].clone();
        self.ed = Editor::with(&n);
        self.view = View::default();
        self.result = Some(out);
        self.again = false;
        self.view.dms = sexagesimal(&self.ed.root);
        self.hist = Some(i);
        (self.multi, self.part) = (0, 0);
    }
    pub(crate) fn clear_history(&mut self) {
        self.history.clear();
        self.hist = None;
    }
    /// Keys while a menu, prompt or app screen is open
    fn screen_key(&mut self, a: &str) {
        const DIGITS: &str = "123456789";
        let hex = |a: &str| DIGITS.find(a).or(match a { "neg" => Some(9), "°" => Some(10), "⁻¹" => Some(11), "sin(" => Some(12), "cos(" => Some(13), "tan(" => Some(14), "mplus" => Some(15), "x" | ")" => Some(16), _ => None });
        match self.stack.last_mut().unwrap() {
            Screen::Menu { title, items, cols, rows, page } => {
                let at = menu_places(title, items, *cols, *rows);
                let pages = at.iter().flatten().map(|p| p.page + 1).max().unwrap_or(1);
                match a {
                    // the pages go round
                    "down" => *page = (*page + 1) % pages,
                    "up" => *page = (*page + pages - 1) % pages,
                    "ac" | "del" | "left" => { self.stack.pop(); }
                    // "2, 3 or 4 unknowns?" style menus are answered with the number itself
                    _ => if let Some(i) = items.iter().position(|x| x.label == a).or(hex(a).filter(|_| !numeric(items)).and_then(|n| at.iter().position(|p| p.is_some_and(|p| p.page == *page && p.n == n)))) { self.pick(i) },
                }
            }
            Screen::Lines { lines, at } => match a {
                "down" => *at = (*at + 1).min(lines.len().saturating_sub(per_page(lines.len()))),
                "up" => *at = at.saturating_sub(1),
                "ac" | "eq" | "del" => { self.stack.pop(); }
                _ => {}
            },
            Screen::Solved { .. } => self.solved_key(a),
            Screen::Answers { shift, .. } if a == "right" => *shift = (*shift + 1).min(40),
            Screen::Answers { shift, .. } if a == "left" => *shift = shift.saturating_sub(1),
            Screen::Answers { list, at, decimal, shift } => { *shift = 0; match a {
                "eq" if *at + 1 >= list.len() => { self.stack.pop(); self.select(0, 0) }
                "eq" => *at += 1,
                "down" => *at = (*at + 1).min(list.len() - 1),
                "up" => *at = at.saturating_sub(1),
                "sd" => *decimal = !*decimal,
                "ac" => { self.stack.pop(); self.select(0, 0) }
                _ => {}
            } },
            Screen::Values { rows, page, .. } => match a {
                "down" => *page = (*page + 1).min(rows.len().div_ceil(6) - 1),
                "up" => *page = page.saturating_sub(1),
                "ac" | "eq" | "del" => { self.stack.pop(); }
                _ => {}
            },
            Screen::Done { .. } => if a == "ac" { self.stack.pop(); },
            Screen::Fault(_) => if matches!(a, "ac" | "eq" | "del" | "left" | "right") {
                self.stack.pop();
                if let (Some(Screen::Ask { ed, .. }), "ac") = (self.stack.last_mut(), a) {
                    *ed = Editor::default();
                }
            },
            Screen::Memory => if matches!(a, "ac" | "eq" | "del") { self.stack.pop(); },
            Screen::Confirm { then, .. } => match a {
                "eq" => { let then = then.clone(); self.stack.pop(); then(self) }
                "ac" => { self.stack.pop(); }
                _ => {}
            },
            Screen::Ask { names, at, ed, then } => match a {
                "eq" => {
                    let last = *at + 1 >= names.len();
                    if ed.is_empty() {
                        let then = then.clone();
                        self.asked = names[*at].clone();
                        self.stack.pop();
                        return then(self);
                    }
                    let (name, typed) = (names[*at].clone(), ed.root.clone());
                    match self.eval(&typed) {
                        Ok(v) => {
                            self.vars.insert(name, v);
                            if let Some(Screen::Ask { at, ed, .. }) = self.stack.last_mut() {
                                *ed = Editor::default();
                                *at += !last as usize;
                            }
                        }
                        // what was typed stays, to be put right
                        Err(e) => self.soft_fail(e),
                    }
                }
                "up" if ed.is_empty() => *at = at.saturating_sub(1),
                "down" if ed.is_empty() => *at = (*at + 1).min(names.len() - 1),
                "ac" if !ed.is_empty() => *ed = Editor::default(),
                "ac" => { self.stack.pop(); self.clear_line(); }
                "=" | ":" => {}
                _ => { type_into(ed, a, true); }
            },
            Screen::Main { sel } => {
                let flip = self.set.arabic; // the Arabic menu runs right to left
                match a {
                    "right" | "left" => *sel = (*sel + if (a == "right") != flip { 1 } else { 10 }) % 11,
                    "up" => *sel = sel.checked_sub(4).unwrap_or(*sel),
                    "down" => *sel = if *sel + 4 < 11 { *sel + 4 } else { *sel },
                    "ac" => { self.stack.pop(); }
                    "eq" => { let i = *sel; self.pick(i) }
                    _ => if let Some(i) = hex(a) { self.pick(i) },
                }
            }
            _ => self.app_key(a),
        }
    }
    /// Choose a menu entry (key or mouse)
    pub fn pick(&mut self, i: usize) {
        match self.stack.last() {
            Some(Screen::Menu { items, .. }) if i < items.len() && !items[i].label.is_empty() => {
                let run = items[i].run.clone();
                self.stack.pop();
                run(self);
            }
            Some(Screen::Main { .. }) if i < APPS.len() => {
                self.stack.clear();
                self.start(APPS[i].0);
            }
            _ => {}
        }
    }

    /* ---------- menus ---------- */
    fn setup_menu(&mut self) {
        fn choose(title: &'static str, list: Vec<(&'static str, fn(&mut Settings))>) -> Item {
            item(title.trim_end_matches('?'), move |c| { let v = list.iter().map(|(l, f)| { let f = *f; item(*l, move |c| f(&mut c.set)) }).collect(); c.menu(if title == "Auto Calc?" { "Auto Calculation?" } else if title.ends_with('?') { title } else { "" }, v) })
        }
        let digits = |fix: bool| item(if fix { "Fix" } else { "Sci" }, move |c| {
            let v = (0..10).map(|n| item(n.to_string(), move |c| c.set.fmt = if fix { Fmt::Fix(n) } else { Fmt::Sci(if n == 0 { 10 } else { n }) }));
            // key 1 should choose 1, so 0 goes last
            let mut v: Vec<Item> = v.collect();
            v.rotate_left(1);
            c.menu(&format!("1:Fix\n2:Sci\n3:Norm\n>{}:Select 0~9", if fix { "Fix" } else { "Sci" }), v)
        });
        let formats = item("Number Format", move |c| {
            let v = vec![digits(true), digits(false), item("Norm", |c| c.menu("1:Fix\n2:Sci\n3:Norm\n>Norm:Select 1~2", vec![item("1", |c| c.set.fmt = Fmt::Norm1), item("2", |c| c.set.fmt = Fmt::Norm2)]))];
            c.menu("", v)
        });
        self.menu("", vec![
            choose("Input/Output", vec![("MathI/MathO", |s| (s.math_in, s.exact_out) = (true, true)), ("MathI/DecimalO", |s| (s.math_in, s.exact_out) = (true, false)),
                ("LineI/LineO", |s| (s.math_in, s.exact_out) = (false, true)), ("LineI/DecimalO", |s| (s.math_in, s.exact_out) = (false, false))]),
            choose("Angle Unit", vec![("Degree", |s| s.angle = Angle::Deg), ("Radian", |s| s.angle = Angle::Rad), ("Gradian", |s| s.angle = Angle::Gra)]),
            formats,
            choose("Engineer Symbol?", vec![("On", |s| s.eng_symbol = true), ("Off", |s| s.eng_symbol = false)]),
            choose("Fraction Result", vec![("ab/c", |s| s.mixed = true), ("d/c", |s| s.mixed = false)]),
            choose("Complex", vec![("a+bⅈ", |s| s.polar = false), ("r∠θ", |s| s.polar = true)]),
            item("Statistics", |c| c.menu("Frequency?", vec![item("On", |c| c.set.stat_freq = true), item("Off", |c| c.set.stat_freq = false)])),
            item("Spreadsheet", |c| c.menu("", vec![choose("Auto Calc?", vec![("On", |s| s.auto_calc = true), ("Off", |s| s.auto_calc = false)]),
                choose("Show Cell", vec![("Formula", |s| s.show_formula = true), ("Value", |s| s.show_formula = false)])])),
            item("Equation/Func", |c| c.menu("Complex Result?", vec![item("On", |c| c.set.eq_complex = true), item("Off", |c| c.set.eq_complex = false)])),
            choose("Table", vec![("f(x)", |s| s.table_g = false), ("f(x),g(x)", |s| s.table_g = true)]),
            choose("Decimal Mark", vec![("Dot", |s| s.comma = false), ("Comma", |s| s.comma = true)]),
            choose("Digit Separator?", vec![("On", |s| s.separator = true), ("Off", |s| s.separator = false)]),
            choose("Font Size", vec![("Normal Font", |s| s.small_font = false), ("Small Font", |s| s.small_font = true)]),
            choose("Language", vec![("English", |s| s.arabic = false), ("عربي", |s| s.arabic = true)]),
            item("QR Code", |c| c.message("QR is not available")),
            item("Contrast", |c| { let v = (1..=5).map(|n| item(n.to_string(), move |c| c.set.contrast = n)).collect(); c.menu("Contrast\n>Select 1~5", v) }),
        ]);
    }
    fn reset_menu(&mut self) {
        fn memory(c: &mut Calc) {
            let set = c.set;
            *c = Calc { set, ..Calc::default() };
        }
        fn setup(c: &mut Calc) {
            c.set = Settings { arabic: c.set.arabic, ..Settings::default() };
        }
        let ask = |label: &'static str, f: fn(&mut Calc)| item(label, move |c| c.stack.push(Screen::Confirm { what: label, then: act(move |c| { f(c); c.stack.push(Screen::Done { what: label }) }) }));
        self.menu("Reset?", vec![ask("Setup Data", |c| { setup(c); c.start(App::Calculate) }), ask("Memory", memory), ask("Initialize All", |c| { setup(c); memory(c) })]);
    }
    /// Constants and units: categories, then a page of small labels
    fn grouped(&mut self, all: Vec<(&'static str, String, String)>, cols: usize) {
        let mut groups: Vec<&'static str> = vec![];
        for x in &all {
            if !groups.contains(&x.0) {
                groups.push(x.0);
            }
        }
        let all = Rc::new(all);
        self.menu("", groups.into_iter().map(|g| {
            let all = all.clone();
            item(g, move |c| {
                let v = all.iter().filter(|x| x.0 == g).map(|x| { let t = x.2.clone(); item(x.1.clone(), move |c| c.put(&t)) }).collect();
                c.menu_grid("", v, cols, 6)
            })
        }).collect());
    }
    fn const_menu(&mut self) {
        // the small names have pictures of their own
        self.grouped(data::CONSTANTS.iter().enumerate().map(|(i, x)| (x.0, char::from_u32(0xe200 + i as u32).unwrap().to_string(), format!("const:{i}"))).collect(), 3);
    }
    fn conv_menu(&mut self) {
        self.grouped(data::conversions().iter().enumerate().map(|(i, x)| (x.group, x.label.clone(), format!("conv:{i}"))).collect(), 2);
    }

    /* ---------- drawing ---------- */
    pub fn status(&self) -> Vec<&'static str> {
        let math = self.app != BaseN;
        let mut v = vec![];
        let mut add = |on: bool, s| if on { v.push(s) };
        add(self.shift, "S");
        add(self.alpha, "A");
        add(self.vars.get("M").is_some_and(|m| *m != Val::R(Num::int(0))), "M");
        add(self.sto, "STO");
        add(self.app == Complex, "i");
        add(math && self.set.angle == Angle::Deg, "D");
        add(math && self.set.angle == Angle::Rad, "R");
        add(math && self.set.angle == Angle::Gra, "G");
        add(matches!(self.set.fmt, Fmt::Fix(_)), "FIX");
        add(matches!(self.set.fmt, Fmt::Sci(_)), "SCI");
        add(math && self.set.math_in, "Math");
        v
    }
    pub fn frame(&self) -> Frame {
        if self.off {
            return Frame::Off;
        }
        let line = self.line_form();
        match self.stack.last() {
            None => self.calc_frame(),
            Some(Screen::Menu { title, items, cols, rows, page }) => {
                let at = menu_places(title, items, *cols, *rows);
                let pages = at.iter().flatten().map(|p| p.page + 1).max().unwrap_or(1);
                let (foot, heads): (Vec<&str>, Vec<&str>) = title.lines().partition(|l| l.starts_with('>'));
                // the English question is too long for one line
                let heads = heads.into_iter().flat_map(|h| self.t(h).replace("Number of Unknowns?", "Number of\n     Unknowns?").replace("Number of Columns?", "Number of\n     Columns?").lines().map(String::from).collect::<Vec<_>>()).collect();
                Frame::Menu { heads, foot: foot.first().map_or(String::new(), |f| self.t(&f[1..])), small: *rows > 4, page: *page, pages,
                    items: items.iter().enumerate().zip(at).filter(|_| !numeric(items)).filter_map(|((i, it), p)| p.filter(|p| p.page == *page).map(|p| (i, menu_key(p.n), self.t(&it.label), p))).collect() }
            }
            Some(Screen::Answers { list, at, decimal, shift }) => self.answer_frame(&list[*at], *decimal, *shift),
            Some(Screen::Values { title, rows, page }) => Frame::Values { title: title.clone(), page: *page, pages: rows.len().div_ceil(6),
                rows: rows.iter().skip(page * 6).take(6).map(|(n, v)| (n.clone(), cut(&self.show_f(tidy(*v)).plain(), 12))).collect() },
            Some(Screen::Lines { lines, at }) => {
                let n = per_page(lines.len());
                Frame::Lines { lines: lines[*at..].iter().take(n).cloned().collect(), up: *at > 0, down: at + n < lines.len() }
            }
            Some(Screen::Solved { target, diff, done }) => Frame::Lines { lines: self.solved_lines(target, *diff, *done), up: false, down: false },
            Some(Screen::Fault(e)) => self.fault_frame(e),
            Some(Screen::Memory) => Frame::Memory(VARS.iter().map(|n| (italic(n), match self.var(n) { v => self.listed(&v, true) })).collect()),
            Some(Screen::Confirm { what, .. }) => Frame::Notice { message: self.t("Reset OK?"), sub: self.t(what), keys: vec![("[=]", self.t("Yes")), ("[AC]", self.t("Cancel"))], foot: String::new() },
            Some(Screen::Done { what }) => Frame::Notice { message: self.t("Reset!"), sub: self.t(what), keys: vec![], foot: self.t("Press [AC] key") },
            Some(Screen::Ask { names, at, ed, .. }) => Frame::Ask { expr: expression(&self.ed.root, None, line), name: italic(&names[*at]).to_string(),
                input: if ed.is_empty() { self.listed(&self.var(&names[*at]), false) } else { expression(&ed.root, Some(ed), true) }, typing: !ed.is_empty() },
            Some(Screen::Function { second, ed }) => Frame::Calc { expr: Rich::Row(vec![text(if *second { "g(x)=" } else { "f(x)=" }), expression(&ed.root, Some(ed), line)]), result: None, tag: "", line: false, hint: vec![] },
            Some(Screen::Fill { formula, eds, at, old }) => Frame::Fill { title: self.t(if *formula { "Fill Formula" } else { "Fill Value" }),
                rows: eds.iter().enumerate().map(|(i, e)| (self.t([if *formula { "Formula" } else { "Value" }, "Range"][i]), expression(&e.root, Some(e).filter(|_| i == *at && old.is_some()), true), i == *at && old.is_none())).collect() },
            Some(Screen::Main { sel }) => Frame::Main { sel: *sel, first: if *sel < 8 { 0 } else { 4 }, name: self.t(APPS[*sel].1) },
            Some(Screen::Grid(g)) => self.grid_frame(g),
        }
    }
    fn fault_frame(&self, e: &str) -> Frame {
        Frame::Notice { message: self.t(e), sub: String::new(), keys: vec![("[AC]", self.t("Cancel")), ("[◀][▶]", self.t("Goto"))], foot: String::new() }
    }
    fn calc_frame(&self) -> Frame {
        if let Some(e) = &self.error {
            return self.fault_frame(e);
        }
        let parts: Vec<&[Node]> = self.ed.root.split(|n| n.is(":")).collect();
        let whole = self.result.is_none() || self.app == BaseN;
        let nodes = if whole { &self.ed.root[..] } else { parts[self.part.min(parts.len() - 1)] };
        let mut ed = self.ed.clone();
        ed.idle = self.result.is_some();
        let mut expr = vec![expression(nodes, Some(&ed), self.line_form())];
        if !self.note.is_empty() {
            expr.push(text(self.note.clone()));
        }
        let tag = if self.app == BaseN { self.base.name() } else { "" };
        let result = self.result.as_ref().map(|r| {
            let (dec, set) = (View { decimal: true, ..View::default() }, self.style());
            match (&r.shown, &r.pair, r.remainder) {
                (Shown::Base(n), ..) => text(if self.base == Base::Hex { crate::display::hex_digits(&self.base.format(*n)) } else { self.base.format(*n) }),
                (_, Some([(a, x), (b, y)]), _) if self.view == View::default() => Rich::Row(vec![text(format!("{a}=")), real(x, &set, dec), text(format!(",{}=", if *b == "y" { "𝑦" } else { b })), real(y, &set, dec)]),
                (_, _, Some((q, r))) if self.view == View::default() => text(format!("{q}, R={r}")),
                (Shown::Value(v), ..) => {
                    let to = self.ed.root.last().map_or("", |n| n.text());
                    value(v, &set, self.view, if to.starts_with('▸') { to == "▸r∠θ" } else { set.polar })
                }
            }
        });
        let hint = match self.app {
            _ if !self.ed.is_empty() || result.is_some() => vec![],
            Statistics => vec![self.t("Statistics"), self.t(self.stat_name())],
            Matrix | Vector => vec![self.t(if self.app == Matrix { "Matrix" } else { "Vector" })],
            _ => vec![],
        };
        Frame::Calc { expr: Rich::Row(expr), result, tag, line: self.line_form(), hint }
    }
    fn answer_frame(&self, a: &Answer, decimal: bool, shift: usize) -> Frame {
        let view = View { decimal, ..View::default() };
        let num = |n: &Num| real(n, &self.set, view);
        // letters for the ends: a<x<b,c<x
        let mut letters = "abcdefgh".chars();
        let (mut pattern, mut value, mut list) = (vec![], vec![], vec![]);
        let v = match &a.what {
            Found::Value(v) => crate::display::root(v, &self.set, view),
            Found::Message(m) => text(self.t(m)),
            // everything but one number
            Found::Ranges(r, false) if matches!(&r[..], [(None, Some(a)), (Some(b), None)] if a == b) => {
                let a = r[0].1.as_ref().unwrap();
                pattern.push("ⅹ≠a".into());
                list.push(("a=".into(), num(a)));
                Rich::Row(vec![text("ⅹ≠"), num(a)])
            }
            Found::Ranges(r, closed) => {
                let lt = if *closed { "≤" } else { "<" };
                for (i, (lo, hi)) in r.iter().enumerate() {
                    let comma = if i > 0 { "," } else { "" };
                    let mut end = |n: &Num| {
                        let l = letters.next().unwrap_or('?').to_string();
                        list.push((format!("{l}="), num(n)));
                        l
                    };
                    match (lo, hi) {
                        (Some(a), Some(b)) if a == b => {
                            pattern.push(format!("{comma}ⅹ={}", end(a)));
                            value.extend([text(format!("{comma}ⅹ=")), num(a)]);
                        }
                        (Some(a), Some(b)) => {
                            let (p, q) = (end(a), end(b));
                            pattern.push(format!("{comma}{p}{lt}ⅹ{lt}{q}"));
                            value.extend([text(comma), num(a), text(format!("{lt}ⅹ{lt}")), num(b)]);
                        }
                        (Some(a), None) => {
                            pattern.push(format!("{comma}{}{lt}ⅹ", end(a)));
                            value.extend([text(comma), num(a), text(format!("{lt}ⅹ"))]);
                        }
                        (None, Some(b)) => {
                            pattern.push(format!("{comma}ⅹ{lt}{}", end(b)));
                            value.extend([text(format!("{comma}ⅹ{lt}")), num(b)]);
                        }
                        (None, None) => {}
                    }
                }
                Rich::Row(value)
            }
        };
        let mut head: Vec<Rich> = a.head.iter().map(|h| text(h.clone())).collect();
        if !pattern.is_empty() {
            head.push(text(pattern.concat()));
        }
        Frame::Answer { head, value: v, list, decimal, shift }
    }
}
/// Lines shown at once: long lists use the small letters
fn per_page(n: usize) -> usize {
    if n > 4 { 6 } else { 4 }
}
/// The key that picks the nth place of a menu
pub fn menu_key(i: usize) -> String {
    ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "M", "x"].get(i).copied().unwrap_or("").into()
}
fn numeric(items: &[Item]) -> bool {
    items.iter().all(|i| i.label.bytes().all(|b| b.is_ascii_digit()))
}
/// A sum in degrees, minutes and seconds has a result in the same form
fn sexagesimal(n: &[Node]) -> bool {
    n.iter().any(|n| n.is("°")) && n.iter().all(|n| n.is_digit() || ["°", ".", "+", "−", "×", "÷", "(", ")", "neg"].iter().any(|t| n.is(t)))
}
fn variables(n: &[Node]) -> Vec<String> {
    fn walk(n: &[Node], out: &mut Vec<String>) {
        for x in n {
            match x {
                // x inside ∫, d/dx and Σ is their own variable, but their limits may use others
                Node::F(Kind::Int | Kind::Deriv | Kind::Sum, s) => {
                    let mut inner = vec![];
                    walk(&s[0], &mut inner);
                    inner.retain(|v| v != "x");
                    for s in &s[1..] {
                        walk(s, &mut inner);
                    }
                    for v in inner {
                        if !out.contains(&v) {
                            out.push(v);
                        }
                    }
                }
                Node::F(_, s) => s.iter().for_each(|s| walk(s, out)),
                Node::T(t) if VARS.contains(&t.as_str()) && !out.contains(t) => out.push(t.clone()),
                _ => {}
            }
        }
    }
    let mut out = vec![];
    walk(n, &mut out);
    out
}
fn swap(n: &[Node], target: &str) -> Vec<Node> {
    n.iter().map(|x| match x {
        Node::F(k, s) => Node::F(*k, s.iter().map(|s| swap(s, target)).collect()),
        x if x.is(target) => tok("x"),
        x if x.is("x") => tok(target),
        x => x.clone(),
    }).collect()
}
