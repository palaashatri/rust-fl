//! Tests of comparators, converters, groupers, ranges and utilities. The expected values were
//! checked with JIDE Common Layer 3.7.15.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::path::PathBuf;
use std::rc::Rc;

use chrono::{NaiveDate, NaiveDateTime};
use flatlaf::util::number_format::{NumberFormat, RoundingMode};
use flatlaf::{Color, Dimension, Font, Insets, Point, Rectangle, Value};
use flatlaf_jide_oss::comparator::*;
use flatlaf_jide_oss::converter::*;
use flatlaf_jide_oss::grouper::*;
use flatlaf_jide_oss::range::*;
use flatlaf_jide_oss::utils::*;
use flatlaf_jide_oss::validation::*;
use flatlaf_jide_oss::*;

fn date(y: i32, m: u32, d: u32, h: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d).unwrap().and_hms_opt(h, 0, 0).unwrap()
}
fn ctx(s: &str) -> Context {
    Context::new(s)
}
fn sorted(v: &str, f: impl Fn(&str, &str) -> Ordering) -> String {
    let mut v: Vec<&str> = v.split(' ').collect();
    v.sort_by(|a, b| f(a, b));
    v.join(" ")
}

#[test]
fn comparators() {
    assert_eq!(sorted("a10 a2 A3 b1 a a1b a01 a1 10 9 1.5 1.10 -3 -2", |a, b| compare_alphanum(a, b, true)), "-2 -3 1.5 1.10 9 10 A3 a a1 a1b a2 a01 a10 b1");
    assert_eq!(sorted("a10 a2 A3 b1 a a1b a01 a1 10 9 B", |a, b| compare_alphanum(a, b, false)), "9 10 a a1 a1b a2 A3 a01 a10 B b1");
    assert_eq!(sorted("b B a A ab", |a, b| compare_chars(a, b, true)), "A B a ab b");
    assert_eq!(sorted("b B a A ab ä z Ä ß st", |a, b| collate(a, b, Strength::Tertiary)), "a A ä Ä ab b B ß st z");
    assert_eq!((collate("a", "Ä", Strength::Primary), collate("a", "A", Strength::Secondary), collate("a", "ä", Strength::Secondary)), (Ordering::Equal, Ordering::Equal, Ordering::Less));

    let (i, d, s) = (|v: i32| Value::Int(v), double_value, Value::str);
    for (a, b, c, o) in [
        (i(1), d(2.5), "", Ordering::Less),
        (i(-3), i(2), "", Ordering::Less),
        (i(-3), i(2), ABSOLUTE_VALUE, Ordering::Greater),
        (s("a"), s("B"), "", Ordering::Less),
        (s("a"), s("B"), IGNORE_LOCALE, Ordering::Greater),
        (s("a10"), s("a9"), ALPHANUM, Ordering::Greater),
        (Value::Null, s("a"), "", Ordering::Less),
        (Value::Null, Value::Null, "", Ordering::Equal),
        (true.into(), false.into(), "", Ordering::Greater),
        // different types are compared as text
        (s("10"), i(9), "", Ordering::Less),
        (date_value(date(2023, 1, 2, 0)), date_value(date(2023, 1, 1, 5)), "", Ordering::Greater),
    ] {
        assert_eq!(compare_in(&a, &b, &ctx(c)), o, "{a:?} {b:?} {c}");
        assert_eq!(compare_in(&b, &a, &ctx(c)), o.reverse());
    }
    assert_eq!(compare_files("/b/a2".as_ref(), "/a/a10".as_ref(), true), Ordering::Less);
}

#[test]
fn registries() {
    struct Custom(i32);
    let r: Registry<&'static str> = Registry::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    r.on_change(move |e| l.borrow_mut().push(e.clone()));
    let (int, number, any) = (TypeKey::of::<i32>(), TypeKey::of::<AnyNumber>(), TypeKey::of::<AnyValue>());
    r.register(any, "any", "");
    r.register(number, "number", "");
    r.register(int, "int k", "k");
    assert_eq!((r.get(int, &ctx("k")), r.get(int, &ctx("")), r.get(int, &ctx("x"))), (Some("int k"), Some("number"), Some("number")));
    let custom = TypeKey::of_value(&Value::Object(Rc::new(Custom(1))));
    assert!(custom == TypeKey::of::<Custom>() && Custom(1).0 == 1);
    assert_eq!((r.get(custom, &ctx("k")), r.registered(custom, &ctx(""))), (Some("any"), None));
    r.unregister(int, "k");
    r.unregister(int, "k");
    assert_eq!(r.get(int, &ctx("k")), Some("number"));
    r.clear();
    assert_eq!(r.get(int, &ctx("")), None);
    let e = log.borrow();
    assert_eq!((e.len(), &e[3], &e[4]), (5, &RegistrationEvent::Removed(int, ctx("k")), &RegistrationEvent::Cleared));

    let c = ctx("a").array();
    assert!(c.is_array() && c.name() == "a[]" && c.element() == ctx("a") && !c.element().is_array());
    assert_eq!(Context::with_user_object("a", 1), Context::with_user_object("a", 2));
}

#[test]
fn number_converters() {
    let c = ctx("");
    let conv = |k| NumberConverter::new(k);
    use NumberKind::*;
    for (k, v, s) in [
        (Int, 1234.5678, "1,235"),
        (Int, -0.001, "-0"),
        (Int, 1e20, "100,000,000,000,000,000,000"),
        (Double, 1234.5678, "1,234.568"),
        (Percent, 1234.5678, "123,457%"),
        (Currency, 1234.5678, "$1,234.57"),
        (Currency, -5.0, "-$5.00"),
        (Year, 1234567.0, "1234567"),
    ] {
        assert_eq!(conv(k).to_text(&double_value(v), &c), s);
    }
    assert_eq!(conv(Int).to_text(&Value::Null, &c), "");
    let int = |s| conv(Int).to_value(s, &c);
    assert_eq!((int("1,234.5"), int("-5"), int(""), int("abc"), int("12abc"), int(" 7 ")), (Value::Int(1234), Value::Int(-5), Value::Null, Value::Null, Value::Int(12), Value::Null));
    assert_eq!(conv(Natural).to_value("-5", &c), Value::Int(0));
    assert_eq!((conv(Year).to_value("1.9", &c), conv(Year).to_value("300", &c)), (Value::str("1.9"), Value::Int(300)));
    assert_eq!(conv(Byte).to_value("12", &c).as_object::<i8>(), Some(&12));
    assert_eq!(conv(Long).to_value("300", &c).as_object::<i64>(), Some(&300));
    let double = |k, s| conv(k).to_value(s, &c).as_object::<f64>().copied();
    assert_eq!((double(Percent, "25%"), double(Percent, "25"), double(Percent, "0.25"), double(Percent, "abc%")), (Some(0.25), Some(0.25), Some(0.25), None));
    assert_eq!((double(Currency, "$12.50"), double(Currency, "12.5")), (Some(12.5), Some(12.5)));

    let mut z = NumberConverter::with_format(Double, NumberFormat { min_fraction_digits: 1, max_fraction_digits: 1, ..NumberFormat::decimal() });
    assert_eq!(z.to_text(&double_value(-0.001), &c), "-0.0");
    z.avoid_negative_zero = true;
    assert_eq!((z.to_text(&double_value(-0.001), &c), z.to_text(&double_value(-0.1), &c)), ("0.0".into(), "-0.1".into()));
    z.format.rounding = RoundingMode::Up;
    assert_eq!(z.to_text(&double_value(0.11), &c), "0.2");
    assert_eq!(conv(Int).to_text(&Value::Int(5), &Context::with_user_object(FRACTION_NUMBER, "000")), "005");
    NumberConverter::set_grouping_used(false);
    assert_eq!(conv(Int).to_text(&Value::Int(1234), &c), "1234");
    NumberConverter::set_grouping_used(true);
}

#[test]
fn value_converters() {
    // converter, value, text
    let rt = |v: Value, context: &str, s: &str| {
        assert_eq!(to_string_in(&v, &ctx(context)), s);
        let back = from_string_in(s, TypeKey::of_value(&v), &ctx(context));
        assert_eq!(to_string_in(&back, &ctx(context)), s, "back");
    };
    rt(true.into(), "", "True");
    rt(Value::Int(5), "", "5");
    rt(double_value(1.5), "", "1.5");
    rt(double_value(0.25), PERCENT, "25%");
    rt(Value::color(Color::rgba(1, 2, 3, 4)), COLOR_RGB, "1, 2, 3");
    rt(Value::color(Color::rgba(1, 2, 3, 4)), COLOR_RGBA, "1, 2, 3, 4");
    rt(Value::color(Color::rgb(255, 0, 0)), COLOR_HEX, "#FF0000");
    rt(Value::color(Color::rgba(1, 2, 3, 4)), COLOR_HEX_WITH_ALPHA, "#04010203");
    rt(Value::Insets(Insets::new(1, 2, 3, 4)), "", "1; 2; 3; 4");
    rt(Value::Dimension(Dimension::new(1000, 2)), "", "1,000; 2");
    rt(Value::Object(Rc::new(Point::new(1, 2))), "", "1; 2");
    rt(Value::Object(Rc::new(Rectangle::new(1, 2, 3, 4))), "", "1; 2; 3; 4");
    rt(Value::Font(Font::new("Dialog", Font::BOLD | Font::ITALIC, 12.0)), "", "Dialog, BoldItalic, 12");
    rt(Value::Object(Rc::new(PathBuf::from("/a/b"))), "", "/a/b");
    rt(Value::Int(10), MONTH_NAME, "Nov");
    rt(Value::Int(3), QUARTER_NAME, "Qtr 4");
    rt(Value::Int(2023), YEAR_NAME, "2023");
    rt(date_value(date(2023, 11, 14, 22)), "", "Nov 14, 2023");
    rt(date_value(date(2023, 11, 14, 22)), DATE_TIME, "Nov 14, 2023, 10:00:00 PM");
    rt(date_value(date(2023, 11, 14, 22)), TIME, "10:00:00 PM");
    rt(date_value(date(2023, 11, 14, 22)), MONTH, "11/23");
    assert_eq!(to_string_in(&Value::str("abc"), &ctx(PASSWORD)), "***");
    assert_eq!(to_string_in(&Value::str("x\ny"), &ctx(MULTILINE_STRING)), "x\\ny");
    assert_eq!((to_string(&Value::Null), to_string(&Value::str("x")), to_string(&Value::List(Rc::new(vec![1.into(), "a".into()])))), ("".into(), "x".into(), "1; a".into()));

    let from = |s: &str, key, c: &str| from_string_in(s, key, &ctx(c));
    let color = TypeKey::of::<Color>();
    for (s, c, r) in [("1 2 3", "", Some((1, 2, 3))), ("1,2", "", Some((1, 2, 0))), ("abc", "", None), ("", "", None), ("0x010203", COLOR_HEX, Some((1, 2, 3))), ("#123", COLOR_HEX, Some((0, 1, 35))), ("xyz", COLOR_HEX, None)] {
        assert_eq!(from(s, color, c).as_color(), r.map(|(r, g, b)| Color::rgb(r, g, b)), "{s}");
    }
    let font = |s| from(s, TypeKey::of::<Font>(), "").as_font().map(|f| (f.is_bold(), f.is_italic(), f.size()));
    assert_eq!((font("Dialog, Bold, x"), font("Dialog,PLAIN,12"), font("Dialog"), font("")), (Some((true, false, 10)), Some((false, false, 12)), Some((false, false, 10)), None));
    let bool = |s| from(s, TypeKey::of::<bool>(), "").as_bool();
    assert_eq!((bool("true"), bool("FALSE"), bool("yes")), (Some(true), Some(false), None));
    let d = |s, c| from(s, TypeKey::of::<NaiveDateTime>(), c).as_object::<NaiveDateTime>().copied();
    for s in ["Nov 14, 2023", "11/14/23", "11/14/2023", "November 14, 2023", "2023-11-14"] {
        assert_eq!(d(s, ""), Some(date(2023, 11, 14, 0)), "{s}");
    }
    assert_eq!(d("Nov 14, 2023 10:00 PM", DATE_TIME), Some(date(2023, 11, 14, 22)));
    assert_eq!((from("x", TypeKey::of::<NaiveDateTime>(), ""), from("", TypeKey::of::<NaiveDateTime>(), "")), (Value::str("x"), Value::Null));
    for s in ["11/23", "11/2023", "Nov 2023", "2023-11", "11.2023"] {
        assert_eq!(d(s, MONTH), Some(date(2023, 11, 1, 0)), "{s}");
    }
    let month = |s| from(s, TypeKey::of::<i32>(), MONTH_NAME);
    assert_eq!((month("January"), month("dec"), month("1"), month("x"), month("")), (Value::Int(0), Value::Int(11), Value::Int(0), Value::Null, Value::Null));
}

#[test]
fn list_converters() {
    let c = ctx("");
    let ints = |v: &[i32]| Value::List(Rc::new(v.iter().map(|i| Value::Int(*i)).collect()));
    let a = ArrayConverter { separator: "; ".into(), element: TypeKey::of::<i32>() };
    assert_eq!((a.to_text(&ints(&[1, 2]), &c), a.to_value("1; 2", &c), a.to_value("", &c)), ("1; 2".into(), ints(&[1, 2]), ints(&[])));
    assert_eq!(a.to_value("a; 2", &c), Value::List(Rc::new(vec![Value::Null, Value::Int(2)])));

    let e = || EnumConverter { default: Value::Int(2), ..EnumConverter::new("Dir", [(1, "N"), (2, "S"), (4, "W")]) };
    let mut x = e();
    assert_eq!((x.to_text(&Value::Int(4), &c), x.to_text(&Value::Int(9), &c)), ("W".into(), "".into()));
    assert_eq!((x.to_value("N", &c), x.to_value("Q", &c)), (Value::Int(1), Value::Int(2)));
    x.strict = false;
    assert_eq!((x.to_text(&Value::Int(9), &c), x.to_value("Q", &c)), ("9".into(), Value::str("Q")));
    let m = MultipleEnumConverter { separator: "; ".into(), converter: e() };
    assert_eq!((m.to_text(&ints(&[1, 4]), &c), m.to_value("N; W", &c), m.to_value("Q", &c), m.to_value("", &c)), ("N; W".into(), ints(&[1, 4]), ints(&[2]), Value::Null));
    assert_eq!(m.context().name(), "Dir[]");

    let r = Value::Object(Rc::new(IntegerRange::new(1, 5)));
    assert_eq!((to_string(&r), to_string_in(&r, &ctx(RANGE))), ("(Multiple)".into(), "1 - 5".into()));
    assert_eq!(to_string(&Value::Object(Rc::new(IntegerRange::new(3, 3)))), "3");
}

#[test]
fn groupers() {
    let d = date(2023, 11, 14, 22);
    let v = date_value(d);
    let groups: Vec<_> = DateGrouper::ALL.iter().map(|g| (g.name(), g.group(&v).as_int().unwrap(), g.converter_context().map(|c| c.name().to_string()).unwrap_or_default())).collect();
    let expected = [
        ("Year", 2023, "YearName"),
        ("Quarter", 3, "QuarterName"),
        ("Month", 10, "MonthName"),
        ("Week of Year", 46, ""),
        ("Week of Month", 3, ""),
        ("Day of Year", 318, ""),
        ("Day of Month", 14, ""),
        ("Day of Week", 3, ""),
        ("Day of Week in Month", 2, ""),
    ];
    assert_eq!(groups, expected.map(|(a, b, c)| (a.to_string(), b, c.to_string())));
    assert_eq!(DateGrouper::Month.context().name(), "DateMonth");
    assert_eq!((group_value(&v, &ctx("DateMonth")), group_value(&Value::str("x"), &ctx("")), DateGrouper::Year.group(&Value::Null)), (Value::Int(10), Value::str("x"), Value::Null));
    for g in DateGrouper::ALL.iter().skip(1) {
        assert!(g.available_groups().contains(&g.group_of(d)));
    }
}

#[test]
fn ranges() {
    let r = NumericRange::new(1.0, 5.0);
    assert_eq!((NumericRange::new(5.0, 1.0), NumericRange::default(), r.size()), (r, NumericRange::new(0.0, 1.0), 4.0));
    assert!(r.contains(&1.0) && r.contains(&5.0) && !r.contains(&5.1));
    assert_eq!((r.stretch(2.0), r.stretch_both(0.5, 3.0)), (NumericRange::new(-1.0, 7.0), NumericRange::new(2.0, 9.0)));
    assert_eq!(r.intermediate(&NumericRange::new(10.0, 20.0), 0.25), NumericRange::new(3.25, 8.75));
    assert_eq!(r.union(&NumericRange::new(-1.0, 2.0)), NumericRange::new(-1.0, 5.0));
    let mut a = r;
    a.adjust(Some(2.0), None);
    assert_eq!(a, NumericRange::new(2.0, 6.0));
    a.adjust(None, Some(7.0));
    assert_eq!(a, NumericRange::new(3.0, 7.0));
    a.adjust(Some(3.0), Some(9.0));
    assert_eq!(a, NumericRange::new(3.0, 9.0));
    assert_eq!((IntegerRange::new(1, 5).intermediate(&IntegerRange::new(10, 20), 0.25), LongRange::new(1, 5).size()), (IntegerRange::new(3, 9), 4.0));

    let b = BooleanRange { lower: true, upper: true };
    assert!(b.contains(&true) && !b.contains(&false));
    let s = StringRange { lower: "b".into(), upper: "d".into() };
    assert_eq!((s.contains(&"c".into()), s.contains(&"e".into()), s.size()), (true, false, 2.0));

    let t = TimeRange::new(date(2023, 1, 1, 5), date(2023, 1, 1, 1));
    assert_eq!((t.size(), t.contains(&date(2023, 1, 1, 5)), t.contains(&date(2023, 1, 1, 6))), (4.0 * 3_600_000.0, true, false));
    assert_eq!(t.intermediate(&TimeRange::new(date(2023, 1, 1, 3), date(2023, 1, 1, 9)), 0.5), TimeRange::new(date(2023, 1, 1, 2), date(2023, 1, 1, 7)));
    assert_eq!(TimeRange::today().size(), 86_400_000.0);

    let g = AggregatedRange::new([3.0, -1.0, 4.0, 0.0]);
    assert_eq!((g.lower(), g.upper(), g.count, g.positive_sum, g.positive_count, g.negative_sum, g.negative_count), (-1.0, 4.0, 4, 7.0, 3, -1.0, 1));

    let c = CombinedNumericRange::new([NumericRange::new(1.0, 3.0), NumericRange::new(5.0, 9.0)]);
    assert_eq!((c.lower(), c.upper(), c.size(), c.contains(&4.0), c.contains(&2.0)), (1.0, 9.0, 8.0, false, true));
    let m = c.range(0.1, 0.2).unwrap();
    assert!((m.min - 0.2).abs() < 1e-9 && (m.max - 10.6).abs() < 1e-9);
    assert_eq!(CombinedNumericRange::default().range(1.0, 2.0), None);
}

#[test]
fn category_range() {
    let mut r = CategoryRange::new(["b", "a", "c"]);
    assert_eq!((r.lower(), r.upper(), r.minimum(), r.maximum(), r.position(&"a"), r.position(&"x")), (Some("b"), Some("c"), 0.0, 4.0, Some(2), None));
    assert_eq!(r.category(1).map(|c| c.value), Some("b"));
    r.set_comparator(Some(Rc::new(|a, b| b.cmp(a))));
    r.add(Category::with_name("Name", "z"));
    assert_eq!((r.values(), r.maximum()), (vec!["z", "c", "b", "a"], 5.0));
    r.set_maximum(9.0);
    assert_eq!(r.size(), 9.0);
    r.reset();
    r.adjust(Some(Some("c")), Some(Some("b")));
    assert_eq!((r.minimum(), r.maximum()), (1.0, 4.0));
}

#[test]
fn range_morpher() {
    let m = RangeMorpher::new(4, 10);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    m.morph(vec![NumericRange::new(0.0, 10.0)], vec![NumericRange::new(10.0, 30.0)], move |r, last| l.borrow_mut().push((r[0], last)));
    assert!(m.is_morphing());
    let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while m.is_morphing() && std::time::Instant::now() < end {
        flatlaf::ui::timer::run_due(std::time::Instant::now());
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let l = log.borrow();
    assert_eq!(l.iter().map(|x| (x.0.min, x.0.max, x.1)).collect::<Vec<_>>(), [(2.5, 15.0, false), (5.0, 20.0, false), (7.5, 25.0, false), (10.0, 30.0, true)]);
}

#[test]
fn validation() {
    let c = flatlaf::Component::label("");
    let o = ValidationObject { source: c, old_value: 1.into(), new_value: 20.into(), cell: Some((3, 4)) };
    let max: Validator = Rc::new(|o| if o.new_value.as_int() > Some(10) { ValidationResult::error("too large", FailBehavior::Persist) } else { ValidationResult::ok() });
    let never: Validator = Rc::new(|_| panic!());
    let r = validate(&[Rc::new(|_| ValidationResult::ok()), max, never], &o);
    assert_eq!((r.valid, r.message.as_deref(), r.fail_behavior), (false, Some("too large"), FailBehavior::Persist));
    assert!(validate(&[], &o).valid);
}

#[test]
fn text_and_number_utilities() {
    assert_eq!((to_camel_case("HELLO WORLD"), to_camel_case("x"), to_camel_case("")), ("Hello world".into(), "X".into(), "".into()));
    assert_eq!((string_list("[", "]", ", ", &[1, 2]), string_list::<i32>("<", ">", "-", &[]), count_char('a', "banana")), ("[1, 2]".into(), "<>".into(), 3));
    let w = WildcardSupport::default();
    assert_eq!((w.convert("a?b*c+d.(e)"), w.convert("a.b[c]")), ("a.b.*c..*d\\.\\(e\\)".into(), "a\\.b\\[c\\]".into()));
    let v = [1.0, 2.5, 4.0, -3.0];
    assert_eq!((sum(&v), mean(&v), variance(&v, true), variance(&v, false)), (4.5, Some(1.125), Some(9.0625), Some(6.796875)));
    assert!((standard_deviation(&v, true).unwrap() - 3.010398644698074).abs() < 1e-12);
    assert_eq!((numeric_range(&v), mean(&[]), variance(&[3.0], true)), (Some(NumericRange::new(-3.0, 4.0)), None, Some(0.0)));
}

#[test]
fn color_utilities() {
    let c = Color::rgb(100, 150, 200);
    let near = |a: Color, r: i32, g: i32, b: i32| (a.r as i32 - r).abs() <= 2 && (a.g as i32 - g).abs() <= 2 && (a.b as i32 - b).abs() <= 2;
    // JIDE truncates, therefore its colors are slightly darker
    assert!(derived_color(c, 0.5) == c && near(derived_color(c, 0.25), 0x27, 0x4a, 0x6d) && near(derived_color(c, 0.75), 0xb1, 0xca, 0xe3));
    assert!(derived_color(c, 0.0) == Color::rgb(0, 0, 0) && derived_color(c, 1.0) == Color::rgb(255, 255, 255));
    let red = Color::rgb(255, 0, 0);
    assert_eq!((rgb_to_hsl(red), hsl_to_rgb(rgb_to_hsl(c))), ([0.0, 1.0, 0.5], c));
    let d = color_difference(rgb_to_hsl(red), rgb_to_hsl(c));
    assert_eq!((d[0], d[1]), (-150, -52));
    assert_eq!(apply_color_difference([0.0, 1.0, 0.5], [30, -20, 20]), [30.0 / 360.0, 0.8, 0.6]);
    assert!(near(to_grayscale(c), 0x8c, 0x8c, 0x8c) || near(to_grayscale(c), 0x92, 0x92, 0x92), "{:?}", to_grayscale(c));
}

#[test]
fn date_utilities() {
    use DateField::*;
    let (x, y) = (date(2023, 11, 14, 22), date(2024, 1, 3, 10));
    for (f, v) in [(Year, 0.13598901098901098), (Week, 7.071428571428571), (Day, 49.5), (Hour, 1188.0), (Minute, 71280.0), (Second, 4276800.0), (Millisecond, 4276800000.0)] {
        assert!((difference(x, y, f) - v).abs() < 1e-9 && difference(x, y, f) == difference(y, x, f), "{f:?}");
    }
    let msd = |d| most_significant_difference(x, d);
    assert_eq!((msd(y), msd(date(2023, 12, 14, 22)), msd(date(2023, 11, 15, 22)), msd(date(2023, 11, 27, 22)), msd(date(2023, 11, 14, 1)), msd(x)), (Some(Year), Some(Month), Some(Day), Some(Week), Some(Hour), None));
    let other_year = date(2022, 11, 14, 22);
    assert!(is_same_in_field(x, other_year, Month) && !is_same(x, other_year, Month) && !is_same_in_field(x, other_year, Week));
    assert!(is_same(x, date(2023, 11, 12, 0), Week) && is_same(x, date(2023, 11, 18, 0), Week) && !is_same(x, date(2023, 11, 19, 0), Week) && !is_same(x, date(2023, 11, 11, 0), Week));
    let now = chrono::Local::now().naive_local();
    assert!(is_current(now, Hour) && is_previous(adjust_date(now, -7), Week) && is_next(adjust_date(now, 1), Day) && is_next(adjust_month(now, 3), Quarter));
    assert_eq!((adjust_date(date(2023, 1, 31, 5), 1), adjust_month(date(2023, 1, 31, 5), 1)), (date(2023, 2, 1, 5), date(2023, 2, 28, 5)));
    assert_eq!((create_time("14-Nov-2023 22:00:00"), create_time("x")), (Some(x), None));
    assert_eq!(range_of_dates(&[y, x]), Some(TimeRange::new(x, y)));
}

#[test]
fn lists() {
    let mut l = CachedList::new(vec!["a", "b", "a"]);
    assert_eq!((l.index_of(&"a"), l.index_of(&"c")), (Some(0), None));
    l.push("c");
    l.push("a");
    assert_eq!((l.index_of(&"c"), l.index_of(&"a"), l.len()), (Some(3), Some(0), 5));
    l.items_mut().remove(0);
    assert_eq!((l.index_of(&"a"), l.index_of(&"b")), (Some(1), Some(0)));
    let mut s = SortedList::new(vec!["c", "a"], |a: &&str, b: &&str| a.cmp(b));
    assert_eq!((s.insert("b"), s.insert("z")), (1, 3));
    assert_eq!((s.to_vec(), s.index_of(&"c"), s.index_of(&"x"), s.remove(0)), (vec!["a", "b", "c", "z"], Some(2), None, "a"));
}

#[test]
fn priorities() {
    struct P(i32);
    impl Prioritized for P {
        fn priority(&self) -> i32 {
            self.0
        }
    }
    let c = prioritized_comparator::<P>();
    let v = |p: i32| Value::Object(Rc::new(P(p)));
    let mut list = [v(10), Value::from("text"), v(-5), v(3), Value::Null];
    list.sort_by(|a, b| c(a, b));
    let names: Vec<_> = list.iter().map(|v| v.as_object::<P>().map_or(if v.is_null() { "null".into() } else { "text".into() }, |p| p.0.to_string())).collect();
    assert_eq!(names, ["-5", "text", "null", "3", "10"]);
    assert_eq!(c(&v(0), &Value::Null), Ordering::Equal);
    assert_eq!(flatlaf_jide_oss::utils::Insets2D::from(flatlaf::Insets::new(1, 2, 3, 4)), flatlaf_jide_oss::utils::Insets2D::new(1., 2., 3., 4.));
}

/// The expected values were printed by the Java library.
#[test]
fn decimals() {
    use flatlaf_jide_oss::converter;
    use flatlaf_jide_oss::decimal::{self, decimal_value, BigDecimal, DecimalRange};
    use flatlaf_jide_oss::range::Range;
    let d = |s: &str| s.parse::<BigDecimal>().unwrap();
    let list = |s: &str| s.split(' ').map(d).collect::<Vec<_>>();
    let digits = std::num::NonZeroU64::new(7).unwrap();
    let big = "0.1 0.2 0.3 12345678901234567890.123";
    for (v, sum, mean, variance, sample) in [
        ("1.10", "1.10", "1.10", "0", "0"),
        ("1.1 2.25 -3", "0.35", "0.1166667", "5.077222", "7.615833"),
        ("1 2 4", "7", "2.333333", "1.555556", "2.333333"),
        (big, "12345678901234567890.723", "3.086420E+18", "2.857796E+37", "3.810395E+37"),
    ] {
        let v = list(v);
        assert_eq!(decimal::sum(&v), d(sum));
        assert_eq!(decimal::mean(&v, digits), Some(d(mean)));
        assert_eq!(decimal::variance(&v, false, digits), Some(d(variance)));
        assert_eq!(decimal::variance(&v, true, digits), Some(d(sample)));
    }
    assert_eq!(decimal::sum(&[]), d("0"));
    assert!(decimal::mean(&[], digits).is_none() && decimal::range(&[]).is_none() && decimal::standard_deviation(&[], true, digits).is_none());
    assert_eq!(decimal::standard_deviation(&list("1 2 4"), false, digits), Some(d("1.247219")));
    assert_eq!(decimal::standard_deviation(&list("1 2 4"), true, digits), Some(d("1.527525")));
    assert_eq!(decimal::sqrt(&d("0.0001"), digits), Some(d("0.01")));
    assert_eq!(decimal::sqrt(&d("-1"), digits), None);
    assert_eq!(decimal::range(&list(big)), Some(DecimalRange::new(d("12345678901234567890.123"), d("0.1"))));

    let r = DecimalRange::new(d("4"), d("1.5"));
    assert_eq!((r.to_string(), r.size()), ("1.5 - 4".into(), 2.5));
    assert!(r.contains(&d("4")) && !r.contains(&d("4.01")));
    assert_eq!(r.stretch(&d("2")).to_string(), "0.25 - 5.25");
    assert_eq!(r.stretch_both(&d("0.1"), &d("0.2")), DecimalRange::new(d("2.625"), d("3")));
    assert_eq!(r.intermediate(&DecimalRange::new(d("3"), d("10")), &d("0.5")), DecimalRange::new(d("2.25"), d("7")));
    let mut m = r.clone();
    m.adjust(None, Some(d("3")));
    assert_eq!(m, DecimalRange::new(d("0.5"), d("3")));
    assert_eq!(m.union(&r), DecimalRange::new(d("0.5"), d("4")));

    for (v, text) in [
        ("1234567.891", "1,234,567.89"),
        ("0.12345678901234567890", "0.12"),
        ("1E+3", "1,000.00"),
        ("-5", "-5.00"),
        ("0", "0.00"),
        ("12345678901234567890.5", "12,345,678,901,234,567,890.50"),
        ("0.125", "0.12"),
        ("0.135", "0.14"),
        ("99.995", "100.00"),
    ] {
        assert_eq!(converter::to_string(&decimal_value(d(v))), text);
    }
    let key = TypeKey::of::<BigDecimal>();
    let parse = |s: &str| converter::from_string(s, key).as_object::<BigDecimal>().cloned();
    for (text, v) in [("1,234.50", "1234.5"), ("12abc", "12"), ("1E3", "1000"), ("1.5E-2", "0.015"), ("1E", "1"), ("-5", "-5"), (".5", "0.5"), ("0.12345678901234567890", "0.1234567890123456789")] {
        assert_eq!(parse(text), Some(d(v)), "{text}");
    }
    assert!(["", "abc", "  7 ", ".", ",", "é1", "--5"].iter().all(|s| parse(s).is_none()));

    let (a, b) = (decimal_value(d("12345678901234567890.1")), decimal_value(d("12345678901234567890.2")));
    assert_eq!(compare(&a, &b), Ordering::Less);
    assert_eq!(compare_in(&decimal_value(d("-3")), &decimal_value(d("2")), &ctx(ABSOLUTE_VALUE)), Ordering::Greater);
}

/// The expected values were printed by the Java library.
#[test]
fn base64() {
    use flatlaf_jide_oss::utils::{base64_decode, base64_encode, base64_encode_gzip};
    let b: Vec<u8> = (0..70u32).map(|i| (i * 7) as u8).collect();
    let line = "AAcOFRwjKjE4P0ZNVFtiaXB3foWMk5qhqK+2vcTL0tng5+71/AMKERgfJi00O0JJUFdeZWxzeoGI";
    for (n, s) in [(0, ""), (1, "AA=="), (2, "AAc="), (3, "AAcO"), (57, line)] {
        assert_eq!(base64_encode(&b[..n], true), s);
    }
    assert_eq!(base64_encode(&b, true), format!("{line}\nj5adpKuyucDHztXc4w=="));
    assert_eq!(base64_encode(&b, false).len(), 96);
    assert_eq!(base64_decode(&base64_encode(&b, true)), Some(b));
    for (s, v) in [("AAcO", &[0u8, 7, 14][..]), (" A A\ncO\n", &[0, 7, 14]), ("AAc", &[]), ("AA==", &[0]), ("AAc=", &[0, 7]), ("AAcOBw==AAcO", &[0, 7, 14, 7]), ("", &[])] {
        assert_eq!(base64_decode(s).as_deref(), Some(v), "{s}");
    }
    assert_eq!(base64_decode("A*cO"), None);
    assert_eq!(base64_decode("H4sIAAAAAAAA/8tIzcnJV8hAkACAiPnlEQAAAA==").unwrap(), b"hello hello hello");
    assert_eq!(base64_decode(&base64_encode_gzip(b"text", true).unwrap()).unwrap(), b"text");
}
