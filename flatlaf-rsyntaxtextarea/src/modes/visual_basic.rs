//! Generated from `VisualBasicTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 1;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?i:AddHandler)|(?i:AddressOf)|(?i:Alias)|(?i:And)|(?i:AndAlso)|(?i:As)|(?i:ByRef)|(?i:ByVal)|(?i:Call)|(?i:Case)|(?i:Catch)|(?i:CBool)|(?i:CByte)|(?i:CChar)|(?i:CDate)|(?i:CDbl)|(?i:CDec)|(?i:CInt)|(?i:Class)|(?i:CLng)|(?i:CObj)|(?i:Const)|(?i:Continue)|(?i:CSByte)|(?i:CShort)|(?i:CSng)|(?i:CStr)|(?i:CType)|(?i:CUInt)|(?i:CULng)|(?i:CUShort)|(?i:Declare)|(?i:Default)|(?i:Delegate)|(?i:Dim)|(?i:DirectCast)|(?i:Do)|(?i:Each)|(?i:Else)|(?i:ElseIf)|(?i:End)|(?i:EndIf)|(?i:Enum)|(?i:Erase)|(?i:Error)|(?i:Event)|(?i:Exit)|(?i:Finally)|(?i:For)|(?i:Friend)|(?i:Function)|(?i:Get)|(?i:GetType)|(?i:GetXMLNamespace)|(?i:Global)|(?i:GoSub)|(?i:GoTo)|(?i:Handles)|(?i:If)|(?i:If)|(?i:Implements)|(?i:Imports)|(?i:In)|(?i:Inherits)|(?i:Interface)|(?i:Is)|(?i:IsNot)|(?i:Let)|(?i:Lib)|(?i:Like)|(?i:Loop)|(?i:Me)|(?i:Mod)|(?i:Module)|(?i:Module Statement)|(?i:MustInherit)|(?i:MustOverride)|(?i:MyBase)|(?i:MyClass)|(?i:Namespace)|(?i:Narrowing)|(?i:New)|(?i:New)|(?i:Next)|(?i:Not)|(?i:Nothing)|(?i:NotInheritable)|(?i:NotOverridable)|(?i:Of)|(?i:On)|(?i:Operator)|(?i:Option)|(?i:Optional)|(?i:Or)|(?i:OrElse)|(?i:Out)|(?i:Overloads)|(?i:Overridable)|(?i:Overrides)|(?i:ParamArray)|(?i:Partial)|(?i:Private)|(?i:Property)|(?i:Protected)|(?i:Public)|(?i:RaiseEvent)|(?i:ReadOnly)|(?i:ReDim)|(?i:REM)|(?i:RemoveHandler)|(?i:Resume)|(?i:Select)|(?i:Set)|(?i:Shadows)|(?i:Shared)|(?i:Static)|(?i:Step)|(?i:Stop)|(?i:Structure)|(?i:Sub)|(?i:SyncLock)|(?i:Then)|(?i:Throw)|(?i:To)|(?i:Try)|(?i:TryCast)|(?i:TypeOf)|(?i:Using)|(?i:Variant)|(?i:Wend)|(?i:When)|(?i:While)|(?i:Widening)|(?i:With)|(?i:WithEvents)|(?i:WriteOnly)|(?i:Xor)"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:Return)"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:Boolean)|(?i:Byte)|(?i:Char)|(?i:Date)|(?i:Decimal)|(?i:Double)|(?i:Integer)|(?i:Long)|(?i:Object)|(?i:SByte)|(?i:Short)|(?i:Single)|(?i:String)|(?i:UInteger)|(?i:ULong)|(?i:UShort)"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:true)|(?i:false)))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(\n))"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:((?:[A-Za-z])|_))|(?i:\$)))(?:((?:((?:((?:[A-Za-z])|_))|(?i:\$)))|(?:(0|(?:[1-9])))))*))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]))+"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["][^"]*))["]))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["][^"]*))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"'"#, action: 9, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([\(\)]))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([;,\.]))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:\&)|(?i:\&=)|(?i:\*)|(?i:\*=)|(?i:\+)|(?i:\+=)|=|(?i:\-)|(?i:\-=)|(?i:<<)|(?i:<<=)|(?i:>>)|(?i:>>=)|/|(?i:/=)|(?i:\\)|(?i:\\=)|(?i:\^)|(?i:\^=)))"#, action: 11, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))"#, action: 12, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:\&h)(?:((?:(0|(?:[1-9])))|[A-Fa-f]))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))"#, action: 13, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:((?:(0|(?:[1-9])))+(?i:\.)((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))|(?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))))))|(?:((?i:\.)(?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?)))))))|(?:((?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?)))))))))"#, action: 14, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(((?:((?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))|(?:((?i:\&h)(?:((?:(0|(?:[1-9])))|[A-Fa-f]))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))|(?:((?:((?:(0|(?:[1-9])))+(?i:\.)((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))|(?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))))))|(?:((?i:\.)(?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?)))))))|(?:((?:(0|(?:[1-9])))+((?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))|(?:([eE][\+\-]?(?:(0|(?:[1-9])))+(?:(([DRI\&SF]|(?i:UI)|(?i:UL)|(?i:US))?))))))))))(?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?i:\#)|(?i:\\)))+))"#, action: 15, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:([^\t\x0c\r\n \(\)\{\}\[\];,\.=><!\~\?:\+\-\*/\&\|\^%"']|(?i:\#)|(?i:\\)))+))"#, action: 16, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 5, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n]+"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?i:://)|(?i:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:((?:((?:[A-Za-z])|_))|(?:(0|(?:[1-9])))|[\-\.\~]))|[%]))*))(?:([/\$]|(?:[A-Za-z])|(?:(0|(?:[1-9]))))))?))"#, action: 18, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 19, kind: Kind::Normal },
    ],
    eof: &[(0, 4), (1, 19)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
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
            l.add_null_token();
            true
        }
        5 => {
            l.add(t::IDENTIFIER);
            false
        }
        6 => {
            l.add(t::WHITESPACE);
            false
        }
        7 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        8 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        9 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        10 => {
            l.add(t::SEPARATOR);
            false
        }
        11 => {
            l.add(t::OPERATOR);
            false
        }
        12 => {
            l.add(t::LITERAL_NUMBER_DECIMAL_INT);
            false
        }
        13 => {
            l.add(t::LITERAL_NUMBER_HEXADECIMAL);
            false
        }
        14 => {
            l.add(t::LITERAL_NUMBER_FLOAT);
            false
        }
        15 => {
            l.add(t::ERROR_NUMBER_FORMAT);
            false
        }
        16 => {
            l.add(t::ERROR_IDENTIFIER);
            false
        }
        17 => {
            false
        }
        18 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        19 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
