//! Services for logging in (`org.jdesktop.swingx.auth`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{channel, TryRecvError};
use std::sync::Arc;

use argon2::Argon2;
use chacha20poly1305::aead::{Aead, Generate, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use flatlaf::ui::timer::Timer;

/// User name, password and optional server.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Credentials {
    pub user_name: String,
    pub password: String,
    pub server: Option<String>,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials").field("user_name", &self.user_name).field("password", &"…").field("server", &self.server).finish()
    }
}

/// Checks credentials. The result is an error message if the check itself failed.
pub type Authenticator = Arc<dyn Fn(&Credentials) -> Result<bool, String> + Send + Sync>;

/// What happened during a login (`LoginEvent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginEvent {
    Started,
    Succeeded,
    /// Contains the reason if the credentials could not be checked.
    Failed(Option<String>),
    Canceled,
}

type LoginListener = Rc<dyn Fn(&LoginEvent)>;

/// Authenticates users (`LoginService`).
///
/// Unless the service is synchronous, the check is made in another thread;
/// the listeners are always invoked in the UI thread.
pub struct LoginService {
    authenticator: Authenticator,
    synchronous: Cell<bool>,
    server: RefCell<Option<String>>,
    roles: RefCell<Vec<String>>,
    listeners: RefCell<Vec<(u64, LoginListener)>>,
    next_id: Cell<u64>,
    /// polls the result of the running check
    timer: Timer,
}

impl LoginService {
    pub fn new(f: impl Fn(&Credentials) -> Result<bool, String> + Send + Sync + 'static) -> Rc<LoginService> {
        Rc::new(LoginService {
            authenticator: Arc::new(f),
            synchronous: Cell::new(false),
            server: RefCell::default(),
            roles: RefCell::default(),
            listeners: RefCell::default(),
            next_id: Cell::new(1),
            timer: Timer::new(),
        })
    }
    /// A service that knows all passwords (`SimpleLoginService`).
    pub fn simple(passwords: HashMap<String, String>) -> Rc<LoginService> {
        LoginService::new(move |c| Ok(passwords.get(&c.user_name).is_some_and(|p| *p == c.password)))
    }

    /// Checks credentials in this thread.
    pub fn authenticate(&self, c: &Credentials) -> Result<bool, String> {
        (self.authenticator)(c)
    }
    pub fn is_synchronous(&self) -> bool {
        self.synchronous.get()
    }
    pub fn set_synchronous(&self, v: bool) {
        self.synchronous.set(v);
    }
    /// Server that is used if the credentials do not contain one.
    pub fn server(&self) -> Option<String> {
        self.server.borrow().clone()
    }
    pub fn set_server(&self, s: Option<&str>) {
        *self.server.borrow_mut() = s.map(Into::into);
    }
    pub fn user_roles(&self) -> Vec<String> {
        self.roles.borrow().clone()
    }
    pub fn set_user_roles(&self, roles: Vec<String>) {
        *self.roles.borrow_mut() = roles;
    }
    /// Adds a listener and returns its ID.
    pub fn add_listener(&self, f: impl Fn(&LoginEvent) + 'static) -> u64 {
        let id = self.next_id.replace(self.next_id.get() + 1);
        self.listeners.borrow_mut().push((id, Rc::new(f)));
        id
    }
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow_mut().retain(|x| x.0 != id);
    }
    fn fire(&self, e: &LoginEvent) {
        let l = self.listeners.borrow().clone();
        l.iter().for_each(|x| x.1(e));
    }
    fn finish(&self, r: Result<bool, String>) {
        if r == Ok(true) {
            user_permissions::set_roles(self.user_roles());
        }
        self.fire(&match r {
            Ok(true) => LoginEvent::Succeeded,
            Ok(false) => LoginEvent::Failed(None),
            Err(e) => LoginEvent::Failed(Some(e)),
        });
    }

    /// Checks credentials and informs the listeners. A check that is still running is ignored.
    pub fn start_authentication(self: &Rc<Self>, c: Credentials) {
        let c = Credentials { server: c.server.or_else(|| self.server()), ..c };
        self.timer.stop();
        if self.is_synchronous() {
            self.finish(self.authenticate(&c));
            return;
        }
        self.fire(&LoginEvent::Started);
        let (tx, rx) = channel();
        let f = self.authenticator.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f(&c));
        });
        let this = Rc::downgrade(self);
        self.timer.start(20, Some(20), move || {
            let Some(this) = this.upgrade() else { return };
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("The login service failed.".into()),
            };
            this.timer.stop();
            this.finish(result);
        });
    }
    pub fn is_authenticating(&self) -> bool {
        self.timer.is_running()
    }
    /// Ignores the result of the running check. The thread ends when the check is done.
    pub fn cancel_authentication(&self) {
        if self.is_authenticating() {
            self.timer.stop();
            self.fire(&LoginEvent::Canceled);
        }
    }
}

//---- permissions ----

/// Roles of the user who logged in last in this application (`UserPermissions`).
///
/// A [`LoginService`] sets the roles after a successful login (see [`LoginService::set_user_roles`]).
pub mod user_permissions {
    use super::*;

    type RolesListener = Rc<dyn Fn(&[String])>;
    thread_local! {
        static ROLES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static LISTENERS: RefCell<(u64, Vec<(u64, RolesListener)>)> = const { RefCell::new((0, Vec::new())) };
    }
    pub fn roles() -> Vec<String> {
        ROLES.with_borrow(|r| r.clone())
    }
    /// Sets the roles and informs the listeners. Use an empty list when the user logs out.
    pub fn set_roles(roles: Vec<String>) {
        if ROLES.with_borrow(|r| *r == roles) {
            return;
        }
        ROLES.set(roles.clone());
        let l = LISTENERS.with_borrow(|l| l.1.clone());
        l.iter().for_each(|x| x.1(&roles));
    }
    pub fn is_user_in_role(role: &str) -> bool {
        ROLES.with_borrow(|r| r.iter().any(|x| x == role))
    }
    /// Whether the user has at least one of the roles.
    pub fn is_user_in_any_role(roles: &[&str]) -> bool {
        roles.iter().any(|r| is_user_in_role(r))
    }
    /// Whether the user has all roles.
    pub fn is_user_in_all_roles(roles: &[&str]) -> bool {
        roles.iter().all(|r| is_user_in_role(r))
    }
    /// Adds a function that is invoked when the roles change, and returns its ID.
    pub fn add_listener(f: impl Fn(&[String]) + 'static) -> u64 {
        LISTENERS.with_borrow_mut(|l| {
            l.0 += 1;
            l.1.push((l.0, Rc::new(f)));
            l.0
        })
    }
    pub fn remove_listener(id: u64) {
        LISTENERS.with_borrow_mut(|l| l.1.retain(|x| x.0 != id));
    }
}

//---- user names ----

/// Remembers user names (`UserNameStore` and `DefaultUserNameStore`).
#[derive(Debug, Default)]
pub struct UserNameStore {
    names: RefCell<Vec<String>>,
    file: Option<PathBuf>,
}

impl UserNameStore {
    pub fn new() -> UserNameStore {
        UserNameStore::default()
    }
    /// The names are stored in a text file, one per line.
    pub fn with_file(file: &Path) -> UserNameStore {
        let s = UserNameStore { names: RefCell::default(), file: Some(file.into()) };
        s.load();
        s
    }
    pub fn load(&self) {
        if let Some(t) = self.file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
            *self.names.borrow_mut() = t.lines().filter(|l| !l.is_empty()).map(Into::into).collect();
        }
    }
    pub fn save(&self) -> io::Result<()> {
        let Some(f) = &self.file else { return Ok(()) };
        if let Some(d) = f.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(f, self.names.borrow().iter().map(|n| format!("{n}\n")).collect::<String>())
    }
    pub fn user_names(&self) -> Vec<String> {
        self.names.borrow().clone()
    }
    pub fn set_user_names(&self, names: Vec<String>) {
        *self.names.borrow_mut() = names;
    }
    pub fn contains(&self, name: &str) -> bool {
        self.names.borrow().iter().any(|n| n == name)
    }
    pub fn add(&self, name: &str) {
        if !self.contains(name) {
            self.names.borrow_mut().push(name.into());
        }
    }
    pub fn remove(&self, name: &str) {
        self.names.borrow_mut().retain(|n| n != name);
    }
}

//---- passwords ----

/// Remembers passwords (`PasswordStore`).
pub trait PasswordStore {
    fn get(&self, user: &str, server: Option<&str>) -> Option<String>;
    /// Returns whether the password was stored.
    fn set(&self, user: &str, server: Option<&str>, password: &str) -> bool;
    fn remove(&self, user: &str);
}

type Entry = ((String, String), String);

const MAGIC: &[u8; 4] = b"FKC1";
const SALT: usize = 16;

/// Passwords in a file that is encrypted with a master password (`KeyChain`).
///
/// The format is different from the one of Java, which uses weaker algorithms:
/// XChaCha20-Poly1305 with a key that is derived with Argon2id.
pub struct KeyChain {
    file: PathBuf,
    key: Key,
    salt: [u8; SALT],
    entries: RefCell<Vec<Entry>>,
}

fn invalid(s: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, s)
}

impl KeyChain {
    /// Opens a key chain; it is empty if the file does not exist.
    /// Fails if the master password is wrong or the file is damaged.
    pub fn open(file: &Path, master_password: &str) -> io::Result<KeyChain> {
        let data = match std::fs::read(file) {
            Ok(d) => Some(d),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let salt: [u8; SALT] = match &data {
            Some(d) if d.len() > 4 + SALT + 24 && d.starts_with(MAGIC) => d[4..4 + SALT].try_into().map_err(|_| invalid("no key chain"))?,
            Some(_) => return Err(invalid("no key chain")),
            None => <[u8; SALT]>::generate(),
        };
        let mut key = Key::default();
        Argon2::default().hash_password_into(master_password.as_bytes(), &salt, &mut key).map_err(|e| invalid(&e.to_string()))?;
        let mut entries = Vec::new();
        if let Some(d) = data {
            let d = &d[4 + SALT..];
            let nonce = XNonce::try_from(&d[..24]).map_err(|_| invalid("no key chain"))?;
            let text = XChaCha20Poly1305::new(&key).decrypt(&nonce, &d[24..]).map_err(|_| invalid("wrong master password or damaged key chain"))?;
            let mut rest = &text[..];
            let mut next = || -> io::Result<Option<String>> {
                let Some((n, r)) = rest.split_first_chunk::<4>() else { return Ok(None) };
                let n = u32::from_le_bytes(*n) as usize;
                let s = r.get(..n).ok_or_else(|| invalid("damaged key chain"))?;
                rest = &r[n..];
                String::from_utf8(s.to_vec()).map(Some).map_err(|_| invalid("damaged key chain"))
            };
            while let (Some(u), Some(s), Some(p)) = (next()?, next()?, next()?) {
                entries.push(((u, s), p));
            }
        }
        Ok(KeyChain { file: file.into(), key, salt, entries: RefCell::new(entries) })
    }
    /// Writes the encrypted file.
    pub fn store(&self) -> io::Result<()> {
        let mut text = Vec::new();
        for ((u, s), p) in self.entries.borrow().iter() {
            for x in [u, s, p] {
                text.extend((x.len() as u32).to_le_bytes());
                text.extend(x.as_bytes());
            }
        }
        let nonce = XNonce::generate();
        let data = XChaCha20Poly1305::new(&self.key).encrypt(&nonce, &text[..]).map_err(|_| invalid("encryption failed"))?;
        let out: Vec<u8> = MAGIC.iter().chain(&self.salt).chain(nonce.iter()).chain(&data).copied().collect();
        // never leave a half written file
        let tmp = self.file.with_extension("tmp");
        std::fs::write(&tmp, out)?;
        std::fs::rename(&tmp, &self.file)
    }
}

impl PasswordStore for KeyChain {
    fn get(&self, user: &str, server: Option<&str>) -> Option<String> {
        self.entries.borrow().iter().find(|e| e.0 .0 == user && e.0 .1 == server.unwrap_or("")).map(|e| e.1.clone())
    }
    fn set(&self, user: &str, server: Option<&str>, password: &str) -> bool {
        let key = (user.to_string(), server.unwrap_or("").to_string());
        let mut e = self.entries.borrow_mut();
        e.retain(|e| e.0 != key);
        e.push((key, password.into()));
        drop(e);
        self.store().is_ok()
    }
    fn remove(&self, user: &str) {
        self.entries.borrow_mut().retain(|e| e.0 .0 != user);
        let _ = self.store();
    }
}
