//! Generated from `HtaccessTokenMaker.flex` by `tools/convert_flex.py`.
#![allow(unused, non_upper_case_globals, clippy::all)]

use crate::lexer::*;
use crate::token as t;

const YYINITIAL: i32 = 0;
const EOL_COMMENT: i32 = 1;
const INTAG: i32 = 2;
const INATTR_DOUBLE: i32 = 3;
const INATTR_SINGLE: i32 = 4;
const INTERNAL_ATTR_DOUBLE: i32 = -1;
const INTERNAL_ATTR_SINGLE: i32 = -2;
const INTERNAL_INTAG: i32 = -3;

#[derive(Default)]
pub(crate) struct Vars {
}

pub(crate) static GRAMMAR: Grammar = Grammar {
    rules: &[
        Rule { states: &[0], regex: r#"(?:([ \t\x0c]+))"#, action: 0, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?i:\#)))"#, action: 1, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"<(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 2, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:</)(?:((?:([:A-Z_a-z]))(?:((?:([:A-Z_a-z]))|[\-\.0-9]))*))"#, action: 3, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?i:AcceptPathInfo)|(?i:Action)|(?i:AddAlt)|(?i:AddAltByEncoding)|(?i:AddAltByType)|(?i:AddCharset)|(?i:AddDefaultCharset)|(?i:AddDescription)|(?i:AddEncoding)|(?i:AddHandler)|(?i:AddIcon)|(?i:AddIconByEncoding)|(?i:AddIconByType)|(?i:AddInputFilter)|(?i:AddLanguage)|(?i:AddOutputFilter)|(?i:AddOutputFilterByType)|(?i:AddType)|(?i:Allow)|(?i:Anonymous)|(?i:Anonymous_Authoritative)|(?i:Anonymous_LogEmail)|(?i:Anonymous_MustGiveEmail)|(?i:Anonymous_NoUserID)|(?i:Anonymous_VerifyEmail)|(?i:AuthAuthoritative)|(?i:AuthBasicAuthoritative)|(?i:AuthBasicProvider)|(?i:AuthDBMAuthoritative)|(?i:AuthDBMGroupFile)|(?i:AuthDBMType)|(?i:AuthDBMUserFile)|(?i:AuthDigestAlgorithm)|(?i:AuthDigestDomain)|(?i:AuthDigestFile)|(?i:AuthDigestGroupFile)|(?i:AuthDigestNonceFormat)|(?i:AuthDigestNonceLifetime)|(?i:AuthDigestQop)|(?i:AuthGroupFile)|(?i:AuthLDAPAuthoritative)|(?i:AuthLDAPBindDN)|(?i:AuthLDAPBindPassword)|(?i:AuthLDAPCompareDNOnServer)|(?i:AuthLDAPDereferenceAliases)|(?i:AuthLDAPEnabled)|(?i:AuthLDAPFrontPageHack)|(?i:AuthLDAPGroupAttribute)|(?i:AuthLDAPGroupAttributeIsDN)|(?i:AuthLDAPRemoteUserIsDN)|(?i:AuthLDAPUrl)|(?i:AuthName)|(?i:AuthType)|(?i:AuthUserFile)|(?i:BrowserMatch)|(?i:BrowserMatchNoCase)|(?i:CGIMapExtension)|(?i:CharsetDefault)|(?i:CharsetOptions)|(?i:CharsetSourceEnc)|(?i:CheckSpelling)|(?i:ContentDigest)|(?i:CookieDomain)|(?i:CookieExpires)|(?i:CookieName)|(?i:CookieStyle)|(?i:CookieTracking)|(?i:DefaultIcon)|(?i:DefaultLanguage)|(?i:DefaultType)|(?i:Deny)|(?i:DirectoryIndex)|(?i:DirectorySlash)|(?i:EnableMMAP)|(?i:EnableSendfile)|(?i:ErrorDocument)|(?i:Example)|(?i:ExpiresActive)|(?i:ExpiresByType)|(?i:ExpiresDefault)|(?i:FileETag)|(?i:ForceLanguagePriority)|(?i:ForceType)|(?i:Header)|(?i:HeaderName)|(?i:ImapBase)|(?i:ImapDefault)|(?i:ImapMenu)|(?i:IndexIgnore)|(?i:IndexOptions)|(?i:IndexOrderDefault)|(?i:ISAPIAppendLogToErrors)|(?i:ISAPIAppendLogToQuery)|(?i:ISAPIFakeAsync)|(?i:ISAPILogNotSupported)|(?i:ISAPIReadAheadBuffer)|(?i:LanguagePriority)|(?i:LimitRequestBody)|(?i:LimitXMLRequestBody)|(?i:MetaDir)|(?i:MetaFiles)|(?i:MetaSuffix)|(?i:MultiviewsMatch)|(?i:Options)|(?i:Order)|(?i:PassEnv)|(?i:ReadmeName)|(?i:Redirect)|(?i:RedirectMatch)|(?i:RedirectPermanent)|(?i:RedirectTemp)|(?i:RemoveCharset)|(?i:RemoveEncoding)|(?i:RemoveHandler)|(?i:RemoveInputFilter)|(?i:RemoveLanguage)|(?i:RemoveOutputFilter)|(?i:RemoveType)|(?i:RequestHeader)|(?i:Require)|(?i:RewriteBase)|(?i:RewriteCond)|(?i:RewriteEngine)|(?i:RewriteOptions)|(?i:RewriteRule)|(?i:RLimitCPU)|(?i:RLimitMEM)|(?i:RLimitNPROC)|(?i:Satisfy)|(?i:ScriptInterpreterSource)|(?i:ServerSignature)|(?i:SetEnv)|(?i:SetEnvIf)|(?i:SetEnvIfNoCase)|(?i:SetHandler)|(?i:SetInputFilter)|(?i:SetOutputFilter)|(?i:SSIErrorMsg)|(?i:SSITimeFormat)|(?i:SSLCipherSuite)|(?i:SSLOptions)|(?i:SSLProxyCipherSuite)|(?i:SSLProxyVerify)|(?i:SSLProxyVerifyDepth)|(?i:SSLRequire)|(?i:SSLRequireSSL)|(?i:SSLUserName)|(?i:SSLVerifyClient)|(?i:SSLVerifyDepth)|(?i:UnsetEnv)|(?i:XBitHack)"#, action: 4, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:([^ \t\n<\#]+))"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]((?:([^\\"\n]))|(?:((?i:\\)[^\n])))*["]))"#, action: 6, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:(["]([\\][^\n]|[^\\"])*[^"]?))"#, action: 7, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"(?:((?:(["]([\\][^\n]|[^\\"])*[^"]?))["]))"#, action: 8, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"[^\n]"#, action: 5, kind: Kind::Normal },
        Rule { states: &[0], regex: r#"\n"#, action: 9, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([^ \t\n"'=>]+))"#, action: 10, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"(?:([ \t\x0c]+))+"#, action: 0, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"="#, action: 11, kind: Kind::Normal },
        Rule { states: &[2], regex: r#">"#, action: 12, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"["]"#, action: 13, kind: Kind::Normal },
        Rule { states: &[2], regex: r#"[']"#, action: 14, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"[^"]*"#, action: 16, kind: Kind::Normal },
        Rule { states: &[3], regex: r#"["]"#, action: 17, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[^']*"#, action: 16, kind: Kind::Normal },
        Rule { states: &[4], regex: r#"[']"#, action: 17, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[^hwf\n]+"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"(?:(((https?|f(tp|ile))(?i:://)|(?i:www\.))((?:((?:((?:([:/\?\#\[\]@]))|(?:([!\$\&'\(\)\*\+,;=]))|(?:([A-Za-z_0-9\-\.\~]))|[%]))*))(?:([/\$A-Za-z0-9])))?))"#, action: 20, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"[hwf]"#, action: 16, kind: Kind::Normal },
        Rule { states: &[1], regex: r#"\n"#, action: 21, kind: Kind::Normal },
    ],
    eof: &[(0, 9), (1, 21), (2, 15), (3, 18), (4, 19)],
};

pub(crate) fn init(l: &mut Lexer, v: &mut Vars, initial_token_type: i32) {
    let mut state: i32 = YYINITIAL;
    match initial_token_type {
        INTERNAL_ATTR_DOUBLE => {
            state = INATTR_DOUBLE;
        }
        INTERNAL_ATTR_SINGLE => {
            state = INATTR_SINGLE;
        }
        INTERNAL_INTAG => {
            state = INTAG;
        }
        _ => {
            state = YYINITIAL;
        }
    }
    l.start = 0;
    l.state = state;
}

pub(crate) fn action(l: &mut Lexer, v: &mut Vars, action: u16) -> bool {
    match action {
        0 => {
            l.add(t::WHITESPACE);
            false
        }
        1 => {
            l.start = l.marked - 1;
            l.state = EOL_COMMENT;
            false
        }
        2 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, l.start_read, t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 1)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = INTAG;
            false
        }
        3 => {
            let mut count: i32 = l.length();
            l.add_range(l.start_read, (l.start_read + 1), t::MARKUP_TAG_DELIMITER);
            l.add_range((l.marked - (count - 2)), (l.marked - 1), t::MARKUP_TAG_NAME);
            l.state = INTAG;
            false
        }
        4 => {
            l.add(t::FUNCTION);
            false
        }
        5 => {
            l.add(t::IDENTIFIER);
            false
        }
        6 => {
            l.add(t::LITERAL_STRING_DOUBLE_QUOTE);
            false
        }
        7 => {
            l.add(t::ERROR_STRING_DOUBLE);
            l.add_null_token();
            true
        }
        8 => {
            l.add(t::ERROR_STRING_DOUBLE);
            false
        }
        9 => {
            l.add_null_token();
            true
        }
        10 => {
            l.add(t::MARKUP_TAG_ATTRIBUTE);
            false
        }
        11 => {
            l.add(t::OPERATOR);
            false
        }
        12 => {
            l.state = YYINITIAL;
            l.add(t::MARKUP_TAG_DELIMITER);
            false
        }
        13 => {
            l.start = l.marked - 1;
            l.state = INATTR_DOUBLE;
            false
        }
        14 => {
            l.start = l.marked - 1;
            l.state = INATTR_SINGLE;
            false
        }
        15 => {
            l.add_range(l.start, (l.start_read - 1), INTERNAL_INTAG);
            true
        }
        16 => {
            false
        }
        17 => {
            l.state = INTAG;
            l.add_range(l.start, l.start_read, t::MARKUP_TAG_ATTRIBUTE_VALUE);
            false
        }
        18 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_DOUBLE);
            true
        }
        19 => {
            l.add_range(l.start, (l.start_read - 1), t::MARKUP_TAG_ATTRIBUTE_VALUE);
            l.add_end(INTERNAL_ATTR_SINGLE);
            true
        }
        20 => {
            let mut temp: i32 = l.start_read;
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_hyperlink(temp, (l.marked - 1), t::COMMENT_EOL);
            l.start = l.marked;
            false
        }
        21 => {
            l.add_range(l.start, (l.start_read - 1), t::COMMENT_EOL);
            l.add_null_token();
            true
        }
        _ => true,
    }
}
