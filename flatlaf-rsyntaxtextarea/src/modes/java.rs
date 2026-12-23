//! Generated from `JavaTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const MLC: i32 = 1;
const DOCCOMMENT: i32 = 2;
const EOL_COMMENT: i32 = 3;
const TEXT_BLOCK: i32 = 4;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"_|abstract|assert|break|case|catch|class|const|continue|default|do|else|enum|exports|extends|final|finally|for|goto|if|implements|import|instanceof|interface|module|native|new|non\-sealed|null|open|opens|package|permits|private|protected|provides|public|record|requires|sealed|static|strictfp|super|switch|synchronized|this|throw|throws|to|transient|transitive|try|uses|void|volatile|while|with"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"yield|return"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"boolean|byte|char|double|float|int|long|short|var"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:true)|(?:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"Appendable|AutoCloseable|CharSequence|Cloneable|Comparable|Iterable|ProcessHandle|ProcessHandle\.Info|Readable|Runnable|StackWalker\.StackFrame|System\.Logger|Thread\.UncaughtExceptionHandler|Boolean|Byte|Character|Character\.Subset|Character\.UnicodeBlock|Class|ClassLoader|ClassValue|Compiler|Double|Enum|Enum\.EnumDesc|Float|InheritableThreadLocal|Integer|Long|Math|Module|ModuleLayer|ModuleLayer\.Controller|Number|Object|Package|Process|ProcessBuilder|ProcessBuilder\.Redirect|Record|Runtime|RuntimePermission|Runtime\.Version|SecurityManager|Short|StackTraceElement|StackWalker|StrictMath|String|StringBuffer|StringBuilder|System|Thread|ThreadGroup|ThreadLocal|Throwable|Void|Character\.UnicodeScript|ProcessBuilder\.Redirect\.Type|Thread\.State|ArithmeticException|ArrayIndexOutOfBoundsException|ArrayStoreException|ClassCastException|ClassNotFoundException|CloneNotSupportedException|EnumConstantNotPresentException|Exception|IllegalAccessException|IllegalArgumentException|IllegalMonitorStateException|IllegalStateException|IllegalThreadStateException|IndexOutOfBoundsException|InstantiationException|InterruptedException|NegativeArraySizeException|NoSuchFieldException|NoSuchMethodException|NullPointerException|NumberFormatException|RuntimeException|SecurityException|StringIndexOutOfBoundsException|TypeNotPresentException|UnsupportedOperationException|AbstractMethodError|AssertionError|BootstrapMethodError|ClassCircularityError|ClassFormatError|Error|ExceptionInInitializerError|IllegalAccessError|IncompatibleClassChangeError|InstantiationError|InternalError|LinkageError|NoClassDefFoundError|NoSuchFieldError|NoSuchMethodError|OutOfMemoryError|StackOverflowError|ThreadDeath|UnknownError|UnsatisfiedLinkError|UnsupportedClassVersionError|VerifyError|VirtualMachineError|Deprecated|FunctionalInterface|Override|SafeVarargs|SuppressWarnings|Closeable|DataInput|DataOutput|Externalizable|FileFilter|FilenameFilter|Flushable|ObjectInput|ObjectInputFilter|ObjectInputFilter\.FilterInfo|ObjectInputValidation|ObjectOutput|ObjectStreamConstants|Serializable|BufferedInputStream|BufferedOutputStream|BufferedReader|BufferedWriter|ByteArrayInputStream|ByteArrayOutputStream|CharArrayReader|CharArrayWriter|Console|DataInputStream|DataOutputStream|File|FileDescriptor|FileInputStream|FileOutputStream|FilePermission|FileReader|FileWriter|FilterInputStream|FilterOutputStream|FilterReader|FilterWriter|InputStream|InputStreamReader|LineNumberInputStream|LineNumberReader|ObjectInputStream|ObjectInputStream\.GetField|ObjectOutputStream|ObjectOutputStream\.PutField|ObjectStreamClass|ObjectStreamField|OutputStream|OutputStreamWriter|PipedInputStream|PipedOutputStream|PipedReader|PipedWriter|PrintStream|PrintWriter|PushbackInputStream|PushbackReader|RandomAccessFile|Reader|SequenceInputStream|SerializablePermission|StreamTokenizer|StringBufferInputStream|StringReader|StringWriter|Writer|CharConversionException|EOFException|FileNotFoundException|InterruptedIOException|InvalidClassException|InvalidObjectException|IOException|NotActiveException|NotSerializableException|ObjectStreamException|OptionalDataException|StreamCorruptedException|SyncFailedException|UncheckedIOException|UnsupportedEncodingException|UTFDataFormatException|WriteAbortedException|IOError|Serial|Collection|Comparator|Deque|Enumeration|EventListener|Formattable|Iterator|List|ListIterator|Map|Map\.Entry|NavigableMap|NavigableSet|Observer|PrimitiveIterator|PrimitiveIterator\.OfDouble|PrimitiveIterator\.OfInt|PrimitiveIterator\.OfLong|Queue|RandomAccess|Set|SortedMap|SortedSet|Spliterator|Spliterator\.OfDouble|Spliterator\.OfInt|Spliterator\.OfLong|Spliterator\.OfPrimitive|AbstractCollection|AbstractList|AbstractMap|AbstractMap\.SimpleEntry|AbstractMap\.SimpleImmutableEntry|AbstractQueue|AbstractSequentialList|AbstractSet|ArrayDeque|ArrayList|Arrays|Base64|Base64\.Decoder|Base64\.Encoder|BitSet|Calendar|Calendar\.Builder|Collections|Currency|Date|Dictionary|DoubleSummaryStatistics|EnumMap|EnumSet|EventListenerProxy|EventObject|FormattableFlags|Formatter|GregorianCalendar|HashMap|HashSet|Hashtable|IdentityHashMap|IntSummaryStatistics|LinkedHashMap|LinkedHashSet|LinkedList|ListResourceBundle|Locale|Locale\.Builder|Locale\.LanguageRange|LongSummaryStatistics|Objects|Observable|Optional|OptionalDouble|OptionalInt|OptionalLong|PriorityQueue|Properties|PropertyPermission|PropertyResourceBundle|Random|ResourceBundle|ResourceBundle\.Control|Scanner|ServiceLoader|SimpleTimeZone|Spliterators|Spliterators\.AbstractDoubleSpliterator|Spliterators\.AbstractIntSpliterator|Spliterators\.AbstractLongSpliterator|Spliterators\.AbstractSpliterator|SpliteratorRandom|Stack|StringJoiner|StringTokenizer|Timer|TimerTask|TimeZone|TreeMap|TreeSet|UUID|Vector|WeakHashMap|Formatter\.BigDecimalLayoutForm|Locale\.Category|Locale\.FilteringMode|ConcurrentModificationException|DuplicateFormatFlagsException|EmptyStackException|FormatFlagsConversionMismatchException|FormatterClosedException|IllegalFormatCodePointException|IllegalFormatConversionException|IllegalFormatException|IllegalFormatFlagsException|IllegalFormatPrecisionException|IllegalFormatWidthException|IllformedLocaleException|InputMismatchException|InvalidPropertiesFormatException|MissingFormatArgumentException|MissingFormatWidthException|MissingResourceException|NoSuchElementException|TooManyListenersException|UnknownFormatConversionException|UnknownFormatFlagsException|ServiceConfigurationError"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([\p{L}\p{Nl}\p{Sc}\p{Pc}]))(?:([\p{L}\p{Nl}\p{Sc}\p{Pc}\p{Nd}\p{Mn}\p{Mc}\p{Cf}\x00-\x08\x0e-\x1b\x7f-\u{9f}]|((?:\\)(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"""""#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([']((?:([^\\']))|(?:((?:\\)(([bstnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))[']))"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(['][^'\n]*))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(['][^'\n]*))[']))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?:\\)(([bstnfr"'\\])|([0123](?:([0-7]))?(?:([0-7]))?)|((?:([0-7]))(?:([0-7]))?)|(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))))))))*["]))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"/\*\*/"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?:/\*\*))"#, action: 17, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(?://))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(@(?:((?:([\p{L}\p{Nl}\p{Sc}\p{Pc}]))(?:([\p{L}\p{Nl}\p{Sc}\p{Pc}\p{Nd}\p{Mn}\p{Mc}\p{Cf}\x00-\x08\x0e-\x1b\x7f-\u{9f}]|((?:\\)(?:(u(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f]))(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))))))*))?))"#, action: 19, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)\{\}\[\]]))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:\+)|(?:\-)|(?:<=)|(?:\^)|(?:\+\+)|<|(?:\*)|(?:>=)|%|(?:\-\-)|>|/|(?:!=)|(?:\?)|(?:>>)|!|(?:\&)|(?:==)|:|(?:>>)|(?:\~)|(?:\|)|(?:\&\&)|(?:>>>)))|(?:(=|(?:\-=)|(?:\*=)|(?:/=)|(?:\|=)|(?:\&=)|(?:\^=)|(?:\+=)|(?:%=)|(?:<<=)|(?:>>=)|(?:>>>=)))))"#, action: 21, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(0[bB](?:((?:([0-1]))((?:((?:([0-1]))|[_]))*(?:([0-1])))?))))"#, action: 22, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))"#, action: 23, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD])))"#, action: 24, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(((?:([1-9]))(?:((?:((?:(0|(?:([1-9]))))|[_]))*(?:(0|(?:([1-9]))))))?)|0))[lL]?))|(?:((?:(0(([xX](?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))((?:((?:((?:(0|(?:([1-9]))))|[A-Fa-f]))|[_]))*(?:((?:(0|(?:([1-9]))))|[A-Fa-f])))?)))|((?:((?:((?:([0-7]))|[_]))*(?:([0-7]))))))))[lL]?))|(?:((?:((?:(0|(?:([1-9]))))+(?:\.)((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))|(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))))|(?:((?:\.)(?:(0|(?:([1-9]))))+((?:([fFdD]?))|(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?)))))))|(?:((?:(0|(?:([1-9]))))+(?:([eE][\+\-]?(?:(0|(?:([1-9]))))+(?:([fFdD]?))))))|((?:(0|(?:([1-9]))))+[fFdD]))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 25, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?:\#)|(?:\\)))+))"#, action: 26, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 26, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 28, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(?:\*/))"#, action: 29, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 30, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[^hwf@\{\n<\*]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 31, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"@(?:((?:((?:author)|(?:deprecated)|(?:exception)|(?:param)|(?:return)|(?:see)|(?:serial)|(?:serialData)|(?:serialField)|(?:since)|(?:throws)|(?:version)))|(?:((?:category)|(?:example)|(?:tutorial)|(?:index)|(?:exclude)|(?:todo)|(?:internal)|(?:obsolete)|(?:threadsafety)))))"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"@"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:\{@)(?:((?:code)|(?:docRoot)|(?:inheritDoc)|(?:link)|(?:linkplain)|(?:literal)|(?:value)))[^\}]*(?:\})"#, action: 32, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\{"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\n"#, action: 33, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<[/]?((?:([A-Za-z]))[^>]*)?>"#, action: 34, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"<"#, action: 27, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:(?:\*/))"#, action: 35, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"\*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^hwf\n]+"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"(?:(((https?|f(tp|ile))(?:://)|(?:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:([A-Za-z]))|_))|(?:(0|(?:([1-9]))))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:([A-Za-z]))|(?:(0|(?:([1-9])))))))?))"#, action: 37, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[hwf]"#, action: 27, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"\n"#, action: 38, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^"\\\n]*"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\\[^\n]?"#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"""""#, action: 39, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"""#, action: 27, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"\n"#, action: 40, kind: Kind::Normal },
    ],
    eof: &[(0, 5), (1, 30), (2, 36), (3, 38), (4, 40)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = 0;
    match initial_token_type {
        t::COMMENT_MULTILINE => {
            state = MLC;
            l.start = 0;
        }
        t::COMMENT_DOCUMENTATION => {
            state = DOCCOMMENT;
            l.start = 0;
        }
        t::LITERAL_STRING_DOUBLE_QUOTE => {
            state = TEXT_BLOCK;
            l.start = 0;
        }
        _ => {
            state = YYINITIAL;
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
            l.state = TEXT_BLOCK;
            false
        }
        9 => {
            l.add(t::LITERAL_CHAR);
            false
        }
        10 => {
            l.add(t::ERROR_CHAR);
            l.add_null_token();
            true
        }
        11 => {
            l.add(t::ERROR_CHAR);
            false
        }
        12 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        13 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        14 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        15 => {
            l.add(t::COMMENT_MULTILINE);
            false
        }
        16 => {
            l.start = l.marked - 2;
            l.state = MLC;
            false
        }
        17 => {
            l.start = l.marked - 3;
            l.state = DOCCOMMENT;
            false
        }
        18 => {
            l.start = l.marked - 2;
            l.state = EOL_COMMENT;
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
            l.state = YYINITIAL;
            l.add_range(l.start, (l.start_read + 1), t::COMMENT_MULTILINE);
            false
        }
        30 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_MULTILINE);
            true
        }
        31 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            }
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_DOCUMENTATION);
            l.start = l.marked;
            false
        }
        32 => {
            let mut temp: i32 = l.start_read;
            if l.start <= (l.start_read - 1) {
                l.add_range(l.start, (l.start_read - 1), t::COMMENT_DOCUMENTATION);
            }
            l.add_range(temp, (l.marked - 1), t::COMMENT_KEYWORD);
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
            l.add_range(temp, (l.marked - 1), t::COMMENT_MARKUP);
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
            l.add_range(l.start, (l.start_read - 1), t::LITERAL_STRING_DOUBLE_QUOTE);
            true
        }
        _ => true,
    }
}
