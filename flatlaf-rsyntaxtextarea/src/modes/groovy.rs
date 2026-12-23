//! Generated from `GroovyTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const DOCCOMMENT: i32 = 2;
const EOL_COMMENT: i32 = 3;
const MULTILINE_STRING_DOUBLE: i32 = 4;
const MULTILINE_STRING_SINGLE: i32 = 5;
const STRING_DOUBLE: i32 = 6;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"abstract|break|case|catch|class|const|continue|default|do|else|enum|extends|final|finally|for|goto|if|it|implements|import|instanceof|interface|native|new|null|package|private|protected|public|static|strictfp|super|switch|synchronized|this|throw|throws|transient|try|void|volatile|while"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"as|assert|def|mixin|property|test|using|in"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"boolean|byte|char|double|float|int|long|short"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Appendable|AutoCloseable|CharSequence|Cloneable|Comparable|Iterable|Readable|Runnable|Thread\.UncaughtExceptionHandler|Boolean|Byte|Character|Character\.Subset|Character\.UnicodeBlock|Class|ClassLoader|ClassValue|Compiler|Double|Enum|Float|InheritableThreadLocal|Integer|Long|Math|Number|Object|Package|Process|ProcessBuilder|ProcessBuilder\.Redirect|Runtime|RuntimePermission|SecurityManager|Short|StackTraceElement|StrictMath|String|StringBuffer|StringBuilder|System|Thread|ThreadGroup|ThreadLocal|Throwable|Void|Character\.UnicodeScript|ProcessBuilder\.Redirect\.Type|Thread\.State|ArithmeticException|ArrayIndexOutOfBoundsException|ArrayStoreException|ClassCastException|ClassNotFoundException|CloneNotSupportedException|EnumConstantNotPresentException|Exception|IllegalAccessException|IllegalArgumentException|IllegalMonitorStateException|IllegalStateException|IllegalThreadStateException|IndexOutOfBoundsException|InstantiationException|InterruptedException|NegativeArraySizeException|NoSuchFieldException|NoSuchMethodException|NullPointerException|NumberFormatException|RuntimeException|SecurityException|StringIndexOutOfBoundsException|TypeNotPresentException|UnsupportedOperationException|AbstractMethodError|AssertionError|BootstrapMethodError|ClassCircularityError|ClassFormatError|Error|ExceptionInInitializerError|IllegalAccessError|IncompatibleClassChangeError|InstantiationError|InternalError|LinkageError|NoClassDefFoundError|NoSuchFieldError|NoSuchMethodError|OutOfMemoryError|StackOverflowError|ThreadDeath|UnknownError|UnsatisfiedLinkError|UnsupportedClassVersionError|VerifyError|VirtualMachineError|Closeable|DataInput|DataOutput|Externalizable|FileFilter|FilenameFilter|Flushable|ObjectInput|ObjectInputValidation|ObjectOutput|ObjectStreamConstants|Serializable|BufferedInputStream|BufferedOutputStream|BufferedReader|BufferedWriter|ByteArrayInputStream|ByteArrayOutputStream|CharArrayReader|CharArrayWriter|Console|DataInputStream|DataOutputStream|File|FileDescriptor|FileInputStream|FileOutputStream|FilePermission|FileReader|FileWriter|FilterInputStream|FilterOutputStream|FilterReader|FilterWriter|InputStream|InputStreamReader|LineNumberInputStream|LineNumberReader|ObjectInputStream|ObjectInputStream\.GetField|ObjectOutputStream|ObjectOutputStream\.PutField|ObjectStreamClass|ObjectStreamField|OutputStream|OutputStreamWriter|PipedInputStream|PipedOutputStream|PipedReader|PipedWriter|PrintStream|PrintWriter|PushbackInputStream|PushbackReader|RandomAccessFile|Reader|SequenceInputStream|SerializablePermission|StreamTokenizer|StringBufferInputStream|StringReader|StringWriter|Writer|CharConversionException|EOFException|FileNotFoundException|InterruptedIOException|InvalidClassException|InvalidObjectException|IOException|NotActiveException|NotSerializableException|ObjectStreamException|OptionalDataException|StreamCorruptedException|SyncFailedException|UncheckedIOException|UnsupportedEncodingException|UTFDataFormatException|WriteAbortedException|IOError|Collection|Comparator|Deque|Enumeration|EventListener|Formattable|Iterator|List|ListIterator|Map|Map\.Entry|NavigableMap|NavigableSet|Observer|PrimitiveIterator|PrimitiveIterator\.OfDouble|PrimitiveIterator\.OfInt|PrimitiveIterator\.OfLong|Queue|RandomAccess|Set|SortedMap|SortedSet|Spliterator|Spliterator\.OfDouble|Spliterator\.OfInt|Spliterator\.OfLong|Spliterator\.OfPrimitive|AbstractCollection|AbstractList|AbstractMap|AbstractMap\.SimpleEntry|AbstractMap\.SimpleImmutableEntry|AbstractQueue|AbstractSequentialList|AbstractSet|ArrayDeque|ArrayList|Arrays|Base64|Base64\.Decoder|Base64\.Encoder|BitSet|Calendar|Calendar\.Builder|Collections|Currency|Date|Dictionary|DoubleSummaryStatistics|EnumMap|EnumSet|EventListenerProxy|EventObject|FormattableFlags|Formatter|GregorianCalendar|HashMap|HashSet|Hashtable|IdentityHashMap|IntSummaryStatistics|LinkedHashMap|LinkedHashSet|LinkedList|ListResourceBundle|Locale|Locale\.Builder|Locale\.LanguageRange|LongSummaryStatistics|Objects|Observable|Optional|OptionalDouble|OptionalInt|OptionalLong|PriorityQueue|Properties|PropertyPermission|PropertyResourceBundle|Random|ResourceBundle|ResourceBundle\.Control|Scanner|ServiceLoader|SimpleTimeZone|Spliterators|Spliterators\.AbstractDoubleSpliterator|Spliterators\.AbstractIntSpliterator|Spliterators\.AbstractLongSpliterator|Spliterators\.AbstractSpliterator|SpliteratorRandom|Stack|StringJoiner|StringTokenizer|Timer|TimerTask|TimeZone|TreeMap|TreeSet|UUID|Vector|WeakHashMap|Formatter\.BigDecimalLayoutForm|Locale\.Category|Locale\.FilteringMode|ConcurrentModificationException|DuplicateFormatFlagsException|EmptyStackException|FormatFlagsConversionMismatchException|FormatterClosedException|IllegalFormatCodePointException|IllegalFormatConversionException|IllegalFormatException|IllegalFormatFlagsException|IllegalFormatPrecisionException|IllegalFormatWidthException|IllformedLocaleException|InputMismatchException|InvalidPropertiesFormatException|MissingFormatArgumentException|MissingFormatWidthException|MissingResourceException|NoSuchElementException|TooManyListenersException|UnknownFormatConversionException|UnknownFormatFlagsException|ServiceConfigurationError"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"addShutdownHook|any|asBoolean|asType|collect|dump|each|eachWithIndex|every|find|findAll|findIndexOf|findIndexValues|findLastIndexOf|getAt|getMetaClass|getMetaPropertyValues|getProperties|grep|hasProperty|identity|inject|inspect|invokeMethod|is|isCase|iterator|metaClass|print|printf|println|putAt|respondsTo|setMetaClass|sleep|split|sprintf|toString|use|with"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""""#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'''"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([btnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))))))))*[']))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))[']))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*\*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\~]?/([^\*\\/]|\\[^\n])([^/\\]|\\[^\n])*/))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))|(?:((?:=\~)))))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:[1-9])(?:((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9])))))?)|0))[lL]?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[bB](?:((?:([0-1]))((?:((?:([0-1]))|[_]))*(?:([0-1])))?))))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:((?:(0|(?:[1-9])))|[A-Fa-f]))((?:((?:((?:(0|(?:[1-9])))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:[1-9])))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD])))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:[1-9])(?:((?:((?:(0|(?:[1-9])))|[_]))*(?:(0|(?:[1-9])))))?)|0))[lL]?))|(?:((?:(0(([xX](?:((?:((?:(0|(?:[1-9])))|[A-Fa-f]))((?:((?:((?:(0|(?:[1-9])))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:[1-9])))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))|(?:((?:((?:(0|(?:[1-9])))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))|(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:[1-9])))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?)))))))|(?:((?:(0|(?:[1-9])))+(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:([fFdD]?))))))|((?:(0|(?:[1-9])))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 30, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf@\{\n<\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 31, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"@(?:((?:((?:author)|(?:deprecated)|(?:exception)|(?:param)|(?:return)|(?:see)|(?:serial)|(?:serialData)|(?:serialField)|(?:since)|(?:throws)|(?:version)))|(?:((?:category)|(?:example)|(?:tutorial)|(?:index)|(?:exclude)|(?:todo)|(?:internal)|(?:obsolete)|(?:threadsafety)))))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"@"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:\{@)(?:((?:code)|(?:docRoot)|(?:inheritDoc)|(?:link)|(?:linkplain)|(?:literal)|(?:value)))[^\}]*(?:\})"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\{"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 33, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<[/]?((?:[A-Za-z])[^>]*)?>"#, action: 34, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?:\*/))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 37, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 38, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^"\\\$\n]*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"""""#, action: 39, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:((?:((?:([\$]))\{[^\}]+\}))|(?:((?:([\$]))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))))))"#, action: 40, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"(?:([\$]))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"""#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 41, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"[^'\\\n]*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"'''"#, action: 42, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"'"#, action: 27, kind: Kind::Normal },
        Rule { states: &[5], regex: r#"\n"#, action: 43, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"[^\n\\\$"]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\n"#, action: 44, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:((?:((?:([\$]))\{[^\}]+\}))|(?:((?:([\$]))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?:\$)))|(?:(0|(?:[1-9])))|((?:\\)(?:(u(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f]))(?:((?:(0|(?:[1-9])))|[A-Fa-f])))))))*))))))"#, action: 40, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"(?:([\$]))"#, action: 27, kind: Kind::Normal },
        Rule { states: &[6], regex: r#"""#, action: 45, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 29), (2, 36), (3, 38), (4, 41), (5, 43), (6, 46)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = t::NULL;
    match initial_token_type {
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = MULTILINE_STRING_DOUBLE;
            l.start = 0;
        }
        t::LITERAL_CHAR => {
            state = MULTILINE_STRING_SINGLE;
            l.start = 0;
        }
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        t::COMMENT_DOCUMENTATION => {
            state = DOCCOMMENT;
            l.start = 0;
        }
        _ => {
            state = t::NULL;
        }
    }
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::RESERVED_WORD);
            false
        }
        1 => {
            l.add(t::RESERVED_WORD_2);
            false
        }
        2 => {
            l.add(t::DATA_TYPE);
            false
        }
        3 => {
            l.add(t::LITERAL_BOOLEAN);
            false
        }
        4 => {
            l.add(t::FUNCTION);
            false
        }
        5 => {
            l.add_null_token();
            true
        }
        6 => {
            l.add(t::IDENTIFIER);
            false
        }
        7 => {
            l.add(t::WHITESPACE);
            false
        }
        8 => {
            l.start = l.marked - 3;
            l.state = MULTILINE_STRING_DOUBLE;
            false
        }
        9 => {
            l.start = l.marked - 3;
            l.state = MULTILINE_STRING_SINGLE;
            false
        }
        10 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        11 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        12 => {
            l.add(t::ERROR_CHAR);
            false
        }
        13 => {
            l.start = l.marked - 1;
            l.state = STRING_DOUBLE;
            false
        }
        14 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        15 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        16 => {
            l.start = l.marked - 3;
            l.state = DOCCOMMENT;
            false
        }
        17 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
            false
        }
        18 => {
            let mut highlighted_as_regex: bool = false;
            if (l.ch(l.start_read) == '~' || l.tokens.is_empty()) {
                l.add(t::REGEX);
                highlighted_as_regex = true;
            } else {
                let mut t: Option<LexToken> = l.last_significant_token();
                if regex_can_follow_groovy(&t) {
                    l.add(t::REGEX);
                    highlighted_as_regex = true;
                }
            }
            if !highlighted_as_regex {
                let mut temp: i32 = (l.start_read + 1);
                l.add_range(l.start_read, l.start_read, t::OPERATOR);
                l.marked = temp;
                l.current = l.marked;
                l.start_read = l.marked;
            }
            false
        }
        19 => {
            l.add(t::ANNOTATION);
            false
        }
        20 => {
            l.add(t::SEPARATOR);
            false
        }
        21 => {
            l.add(t::OPERATOR);
            false
        }
        22 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        23 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        24 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        25 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        26 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        27 => {
            false
        }
        28 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_MULTILINE);
            l.start = l.marked;
            false
        }
        29 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        30 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        31 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        32 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        33 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            true
        }
        34 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            l.add_range(temp, (l.marked - 1), t::PREPROCESSOR);
            l.start = l.marked;
            false
        }
        35 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_DOCUMENTATION);
            false
        }
        36 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.end_read, t::COMMENT_DOCUMENTATION);
            true
        }
        37 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        38 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        39 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 2), t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        40 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            l.add_range(temp, (l.marked - 1), t::VARIABLE);
            l.start = l.marked;
            false
        }
        41 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        42 => {
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 2), t::LITERAL_CHAR);
            false
        }
        43 => {
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_CHAR);
            true
        }
        44 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        45 => {
            l.state = YYINITIAL;
            l.add_range(l.start, l.start_read, t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        46 => {
            l.add_range(l.start, (l.start_read - 1), t::ERROR_STRING_DOUBLE);
            true
        }
        _ => true,
    }
}
