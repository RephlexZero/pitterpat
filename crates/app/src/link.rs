use crate::menu::Order;
use crate::news::{Looked, Update};
use crate::settings::{Settings, folder};
use crate::stage::FILMS;
use crate::{page, platform};
use pitterpat_core::link::{
    Address, CHANGEABLE, ENTER, HIDE, IDLE_MINUTES, MARK, NOW, PROTOCOL, Version, pairs, query, slug,
};
use pitterpat_core::moves::Mood;
use std::borrow::Cow;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const IDLE: Duration = Duration::from_secs(IDLE_MINUTES as u64 * 60);
const PATIENCE: Duration = Duration::from_secs(2);
const RESUME_WITHIN: Duration = Duration::from_secs(600);
const MOST_VISITORS: usize = 16;
const MOST_HEAD: usize = 16 * 1024;
const MOST_HEADERS: usize = 64;
const MOST_BODY: usize = 2048;
const KEY_BYTES: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Change(String),
    Do(Order),
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub settings: Settings,
    pub starts: bool,
    pub feels: Option<bool>,
    pub installed: bool,
    pub store: bool,
    pub cursors: bool,
    pub update: Update,
    pub looked: Looked,
}

impl Status {
    fn render(&self) -> String {
        let settings = self.settings.render();
        let mut out: String = allowed(&settings)
            .filter(|(key, _)| !self.store || *key != "updates")
            .map(|(k, v)| format!("{k} = {v}\n"))
            .collect();
        let (update, newest) = match self.update {
            Update::None => ("none", None),
            Update::Ready(v) => ("ready", Some(v)),
            Update::Working(v) => ("working", Some(v)),
            Update::Failed(v) => ("failed", Some(v)),
        };
        let looked = match self.looked {
            Looked::NotYet => "not-yet",
            Looked::Looking => "looking",
            Looked::Newest => "newest",
            Looked::Unreachable => "unreachable",
        };
        for (key, value) in [
            ("protocol", PROTOCOL.to_string()),
            ("version", Version::running().to_string()),
            ("system", std::env::consts::OS.into()),
            ("cursors", self.cursors.to_string()),
            ("starts", self.starts.to_string()),
            ("installed", self.installed.to_string()),
            ("store", self.store.to_string()),
            ("looked", looked.into()),
            ("update", update.into()),
        ] {
            out += &format!("{key} = {value}\n");
        }
        if let Some(on) = self.feels {
            out += &format!("feels = {on}\n");
        }
        newest.map_or(out.clone(), |v| format!("{out}newest = {v}\n"))
    }
}

fn allowed(text: &str) -> impl Iterator<Item = (&str, &str)> {
    pairs(text).filter(|(key, _)| CHANGEABLE.contains(key) && (FILMS || *key != "obs"))
}

pub enum Before {
    Nothing,
    OnTheWebsite,
    Here { address: Address, shelf: String },
}

struct Room {
    address: Address,
    shelf: String,
    ticket: Mutex<Option<String>>,
    status: Mutex<Status>,
    used: Mutex<Instant>,
    closed: AtomicBool,
    visitors: AtomicUsize,
    wishes: Sender<Wish>,
}

pub struct Link {
    room: Arc<Room>,
    heard: Receiver<Wish>,
}

impl Link {
    pub fn open(status: Status) -> io::Result<Link> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        Ok(Link::listen(listener, Address::new(port, secret()?), new_key()?, Some(new_key()?), status))
    }

    pub fn resume(address: Address, shelf: String, status: Status) -> Option<Link> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, address.port)).ok()?;
        Some(Link::listen(listener, address, shelf, None, status))
    }

    fn listen(
        listener: TcpListener,
        address: Address,
        shelf: String,
        ticket: Option<String>,
        status: Status,
    ) -> Link {
        let (wishes, heard) = channel();
        let room = Arc::new(Room {
            address,
            shelf,
            ticket: Mutex::new(ticket),
            status: Mutex::new(status),
            used: Mutex::new(Instant::now()),
            closed: AtomicBool::new(false),
            visitors: AtomicUsize::new(0),
            wishes,
        });
        let shared = room.clone();
        std::thread::spawn(move || receive(&listener, &shared));
        Link { room, heard }
    }

    pub fn page(&self) -> String {
        let state = lock(&self.room.status).render();
        let ticket = lock(&self.room.ticket).clone().unwrap_or_default();
        let door = Address { token: ticket, ..self.room.address.clone() };
        let shelf = &self.room.shelf;
        format!("http://{}/{shelf}/#{MARK}={door}&{}", door.host(), query(pairs(&state)))
    }

    pub fn wishes(&self) -> impl Iterator<Item = Wish> + '_ {
        self.heard.try_iter()
    }

    pub fn tell(&self, status: Status) {
        *lock(&self.room.status) = status;
    }

    pub fn idle(&self) -> bool {
        lock(&self.room.used).elapsed() > IDLE
    }

    pub fn keep_for_after_the_update(&self) -> io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        forget_the_update();
        options
            .open(resume_file())?
            .write_all(format!("{} {}", self.room.address, self.room.shelf).as_bytes())
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.room.closed.store(true, Ordering::SeqCst);
        let here = SocketAddr::from((Ipv4Addr::LOCALHOST, self.room.address.port));
        let _ = TcpStream::connect_timeout(&here, PATIENCE);
    }
}

pub fn forget_the_update() {
    let _ = std::fs::remove_file(resume_file());
}

fn resume_file() -> PathBuf {
    folder().join("settings-page")
}

pub fn before_the_update() -> Before {
    let file = resume_file();
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    let age = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    let _ = std::fs::remove_file(file);
    if age.is_some_and(|a| a < RESUME_WITHIN) { read_kept(&kept) } else { Before::Nothing }
}

fn read_kept(kept: &str) -> Before {
    let Some((address, place)) = kept.trim().split_once(' ') else {
        return Before::Nothing;
    };
    match Address::parse(address) {
        Some(_) if place.starts_with("http") => Before::OnTheWebsite,
        Some(address) if is_key(place) => Before::Here { address, shelf: place.into() },
        _ => Before::Nothing,
    }
}

fn is_key(text: &str) -> bool {
    text.len() == KEY_BYTES * 2 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn secret() -> io::Result<[u8; KEY_BYTES]> {
    let mut secret = [0; KEY_BYTES];
    platform::random(&mut secret)?;
    Ok(secret)
}

fn new_key() -> io::Result<String> {
    Ok(Address::new(0, secret()?).token)
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

fn receive(listener: &TcpListener, room: &Arc<Room>) {
    while let Ok((stream, _)) = listener.accept() {
        if room.closed.load(Ordering::SeqCst) {
            return;
        }
        if room.visitors.fetch_add(1, Ordering::SeqCst) >= MOST_VISITORS {
            room.visitors.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let room = room.clone();
        std::thread::spawn(move || {
            let _ = serve(stream, &room);
            room.visitors.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

fn serve(mut stream: TcpStream, room: &Room) -> io::Result<()> {
    stream.set_write_timeout(Some(PATIENCE))?;
    let Some(request) = Request::read(&mut stream) else {
        return stream.shutdown(Shutdown::Both);
    };
    let reply = room.answer(&request);
    stream.write_all(reply.head().as_bytes())?;
    stream.write_all(&reply.body)?;
    stream.shutdown(Shutdown::Write)
}

struct Request {
    method: String,
    path: String,
    hosts: Vec<String>,
    origins: Vec<String>,
    body: String,
}

impl Request {
    fn read(stream: &mut TcpStream) -> Option<Request> {
        let until = Instant::now() + PATIENCE;
        let mut seen = Vec::new();
        let head_end = loop {
            if let Some(at) = seen.windows(4).position(|w| w == b"\r\n\r\n") {
                break at;
            }
            if seen.len() > MOST_HEAD {
                return None;
            }
            more(stream, &mut seen, until)?;
        };
        let head = std::str::from_utf8(&seen[..head_end]).ok().filter(|h| h.len() <= MOST_HEAD)?;
        let mut lines = head.split("\r\n");
        let mut first = lines.next()?.split(' ');
        let (method, target, version) = (first.next()?, first.next()?, first.next()?);
        let path = target.split_once('?').map_or(target, |(path, _)| path);
        let headers: Vec<(&str, &str)> =
            lines.map(|l| l.split_once(':').map(|(k, v)| (k, v.trim()))).collect::<Option<_>>()?;
        let named = |name: &str| -> Vec<String> {
            let same = headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name));
            same.map(|(_, v)| v.to_string()).collect()
        };
        let sound = version.starts_with("HTTP/1.")
            && first.next().is_none()
            && headers.len() <= MOST_HEADERS
            && named("transfer-encoding").is_empty();
        let length = match named("content-length").as_slice() {
            [] => 0,
            [one] => one.parse().ok()?,
            _ => return None,
        };
        if !sound || length > MOST_BODY {
            return None;
        }
        let mut request = Request {
            method: method.into(),
            path: path.into(),
            hosts: named("host"),
            origins: named("origin"),
            body: String::new(),
        };
        let body_at = head_end + 4;
        while seen.len() < body_at + length {
            more(stream, &mut seen, until)?;
        }
        request.body = String::from_utf8(seen[body_at..body_at + length].to_vec()).ok()?;
        Some(request)
    }
}

fn more(stream: &mut TcpStream, seen: &mut Vec<u8>, until: Instant) -> Option<()> {
    let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())?;
    stream.set_read_timeout(Some(left)).ok()?;
    let mut part = [0; 2048];
    let count = stream.read(&mut part).ok().filter(|n| *n > 0)?;
    seen.extend_from_slice(&part[..count]);
    Some(())
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    body: Cow<'static, [u8]>,
}

const FORBIDDEN: Reply = Reply { status: "403 Forbidden", ..NOTHING_HERE };
const NOTHING_HERE: Reply = Reply { status: "404 Not Found", kind: PLAIN, body: Cow::Borrowed(&[]) };
const DONE: Reply = Reply { status: "204 No Content", ..NOTHING_HERE };
const PLAIN: &str = "text/plain; charset=utf-8";

impl Reply {
    fn text(body: String) -> Reply {
        Reply { status: "200 OK", kind: PLAIN, body: body.into_bytes().into() }
    }

    fn head(&self) -> String {
        let mut head = format!(
            "HTTP/1.1 {}\r\n\
             Connection: close\r\n\
             Cache-Control: no-store\r\n\
             Content-Security-Policy: {}\r\n\
             Cross-Origin-Opener-Policy: same-origin\r\n\
             Cross-Origin-Resource-Policy: same-origin\r\n\
             Referrer-Policy: same-origin\r\n\
             X-Content-Type-Options: nosniff\r\n",
            self.status,
            page::RULES
        );
        if !self.status.starts_with("204") {
            head += &format!("Content-Type: {}\r\nContent-Length: {}\r\n", self.kind, self.body.len());
        }
        head + "\r\n"
    }
}

impl Room {
    fn answer(&self, r: &Request) -> Reply {
        let host = self.address.host();
        let ours = format!("http://{host}");
        let right_place = matches!(&r.hosts[..], [named] if *named == host);
        let right_page = match &r.origins[..] {
            [] => r.method == "GET",
            [origin] => *origin == ours,
            _ => false,
        };
        if !right_place || !right_page {
            return FORBIDDEN;
        }
        let Some((key, what)) = r.path.strip_prefix('/').and_then(|p| p.split_once('/')) else {
            return NOTHING_HERE;
        };
        let reply = match (r.method.as_str(), what) {
            ("GET", _) if same_secret(key, &self.shelf) => {
                page::file(what).map_or(NOTHING_HERE, |(kind, body)| Reply { status: "200 OK", kind, body })
            }
            ("POST", ENTER) if self.takes(key) => Reply::text(self.address.to_string()),
            (method, what) if same_secret(key, &self.address.token) => self.obey(method, what, &r.body),
            _ => NOTHING_HERE,
        };
        if reply.status != NOTHING_HERE.status {
            *lock(&self.used) = Instant::now();
        }
        reply
    }

    fn takes(&self, ticket: &str) -> bool {
        let mut ours = lock(&self.ticket);
        let fits = ours.as_ref().is_some_and(|t| same_secret(ticket, t));
        if fits {
            *ours = None;
        }
        fits
    }

    fn obey(&self, method: &str, what: &str, body: &str) -> Reply {
        match (method, what) {
            ("GET", "state") => {}
            ("POST", "set") => self.change(body),
            ("POST", "do") => {
                self.act(body);
                return DONE;
            }
            _ => return NOTHING_HERE,
        }
        Reply::text(lock(&self.status).render())
    }

    fn change(&self, text: &str) {
        let change = query(allowed(text));
        if !change.is_empty() {
            let mut status = lock(&self.status);
            status.settings = status.settings.with(&change);
            let _ = self.wishes.send(Wish::Change(change));
        }
    }

    fn act(&self, text: &str) {
        let species = lock(&self.status).settings.look.species;
        let trick = |name: &str| match name {
            HIDE => Some(Mood::Hide),
            _ => species.habits().moves.iter().find(|m| slug(m.label) == name).map(|m| m.mood),
        };
        let order = pairs(text).find_map(|pair| match pair {
            ("perform", name) => trick(name).map(Order::Perform),
            ("starts", "true") => Some(Order::StartWithComputer(true)),
            ("starts", "false") => Some(Order::StartWithComputer(false)),
            ("feels", "true") => Some(Order::Feel(true)),
            ("feels", "false") => Some(Order::Feel(false)),
            ("look_for_update", NOW) => Some(Order::LookForUpdate),
            ("update", NOW) => Some(Order::UpdateNow),
            _ => None,
        });
        if let Some(order) = order {
            let _ = self.wishes.send(Wish::Do(order));
        }
    }
}

fn same_secret(given: &str, ours: &str) -> bool {
    let differing =
        given.bytes().zip(ours.bytes()).fold(0, |all, (a, b)| std::hint::black_box(all | (a ^ b)));
    given.len() == ours.len() && differing == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;
    use pitterpat_core::look::Look;

    fn link() -> Link {
        Link::open(Status::default()).unwrap()
    }

    fn send(link: &Link, raw: &str) -> String {
        let mut stream = TcpStream::connect(link.room.address.host()).unwrap();
        stream.set_read_timeout(Some(PATIENCE * 3)).unwrap();
        let _ = stream.write_all(raw.as_bytes());
        let mut reply = String::new();
        let _ = stream.read_to_string(&mut reply);
        reply
    }

    fn ask(link: &Link, method: &str, to: &str, headers: &str, body: &str) -> String {
        let (host, token) = (link.room.address.host(), &link.room.address.token);
        let length = body.len();
        send(
            link,
            &format!(
                "{method} /{token}/{to} HTTP/1.1\r\nHost: {host}\r\n{headers}Content-Length: {length}\r\n\r\n{body}"
            ),
        )
    }

    fn from_ours(link: &Link) -> String {
        format!("Origin: http://{}\r\n", link.room.address.host())
    }

    fn enter(link: &Link, ticket: &str) -> String {
        let host = link.room.address.host();
        let request = format!("POST /{ticket}/enter HTTP/1.1\r\nHost: {host}\r\n{}\r\n", from_ours(link));
        send(link, &request)
    }

    fn ticket(link: &Link) -> String {
        lock(&link.room.ticket).clone().unwrap()
    }

    fn is_refused(reply: &str, status: &str) -> bool {
        reply.starts_with(&format!("HTTP/1.1 {status} ")) && reply.ends_with("\r\n\r\n")
    }

    #[test]
    fn our_page_reads_the_state_and_changes_it() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.starts_with("HTTP/1.1 200 "), "{state}");
        assert!(!state.contains("Access-Control-Allow"), "no other website may read this: {state}");
        for line in ["speed = 1\n", "protocol = 1\n", "update = none\n", "starts = false\n"] {
            assert!(state.contains(line), "{line} is missing from {state}");
        }
        assert!(!state.contains("offered") && !state.contains("asked_to_start") && !state.contains("told"));
        let changed = ask(&link, "POST", "set", &from_ours(&link), "speed = 1.5\nlook = fox.arctic");
        assert!(changed.contains("speed = 1.5\n") && changed.contains("look = fox.arctic."), "{changed}");
        assert_eq!(link.wishes().collect::<Vec<_>>(), [Wish::Change("speed=1.5&look=fox.arctic".into())]);
    }

    #[test]
    fn values_are_kept_within_bounds_and_unknown_keys_go_nowhere() {
        let link = link();
        let odd = "speed = 900\nmax_fps = -4\nlook = ../../secrets\noffered = 9.9.9\nrun = rm\n";
        let state = ask(&link, "POST", "set", &from_ours(&link), odd);
        assert!(state.contains("speed = 2\n") && state.contains("max_fps = 10\n"), "{state}");
        assert!(state.contains(&format!("look = {}\n", Look::default().code())));
        let heard: Vec<_> = link.wishes().collect();
        assert_eq!(heard, [Wish::Change("speed=900&max_fps=-4&look=../../secrets".into())]);
        ask(&link, "POST", "set", &from_ours(&link), "offered = 9.9.9");
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn obs_mode_reaches_the_page_only_where_it_works() {
        let link = link();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert_eq!(state.contains("obs = false\n"), FILMS, "{state}");
        ask(&link, "POST", "set", &from_ours(&link), "obs = true");
        let wanted = FILMS.then(|| Wish::Change("obs=true".into()));
        assert_eq!(link.wishes().collect::<Vec<_>>(), Vec::from_iter(wanted));
    }

    #[test]
    fn it_performs_every_trick_of_its_animal_and_no_others() {
        let link = link();
        for species in Species::ALL {
            let look = Look { species, coat: 0, ..Look::default() };
            link.tell(Status { settings: Settings { look, ..Settings::default() }, ..Status::default() });
            for m in species.habits().moves {
                ask(&link, "POST", "do", &from_ours(&link), &format!("perform = {}", slug(m.label)));
                assert_eq!(link.wishes().last(), Some(Wish::Do(Order::Perform(m.mood))), "{}", m.label);
            }
        }
        for junk in ["perform = explode", "perform", "update = later", "quit = now", "starts = maybe", ""] {
            ask(&link, "POST", "do", &from_ours(&link), junk);
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn another_name_for_this_computer_is_turned_away() {
        let link = link();
        let Address { port, token, .. } = &link.room.address;
        let right = format!("Host: 127.0.0.1:{port}\r\n");
        for hosts in [
            String::new(),
            format!("Host: localhost:{port}\r\n"),
            format!("Host: evil.example:{port}\r\n"),
            "Host: 127.0.0.1\r\n".into(),
            format!("{right}Host: evil.example\r\n"),
        ] {
            let reply = send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{hosts}\r\n"));
            assert!(is_refused(&reply, "403"), "{hosts}: {reply}");
        }
        let reply = send(&link, &format!("GET /{token}/state HTTP/1.1\r\n{right}\r\n"));
        assert!(reply.starts_with("HTTP/1.1 200 "));
    }

    #[test]
    fn nothing_happens_without_the_token() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let mut close = token.clone().into_bytes();
        close[31] ^= 1;
        let close = String::from_utf8(close).unwrap();
        for path in [
            "/".into(),
            "/state".into(),
            "//state".into(),
            format!("/{close}/state"),
            format!("/{}/state", &token[..31]),
            format!("/{token}0/state"),
            format!("/{token}"),
            format!("/{token}/"),
            format!("/{token}/settings.conf"),
            format!("/{token}/../state"),
            format!("/{token}/state/"),
            format!("x/{token}/state"),
        ] {
            let reply = send(&link, &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
            assert!(is_refused(&reply, "404"), "{path}: {reply}");
        }
        for (method, to) in [("PUT", "set"), ("DELETE", "state"), ("POST", "state"), ("get", "state")] {
            assert!(is_refused(&ask(&link, method, to, &from_ours(&link), ""), "404"), "{method} {to}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn oversized_and_muddled_requests_are_dropped() {
        let link = link();
        let (host, token) = (link.room.address.host(), link.room.address.token.clone());
        let start = format!("POST /{token}/set HTTP/1.1\r\nHost: {host}\r\n");
        for raw in [
            format!("{start}X: {}\r\n\r\n", "x".repeat(MOST_HEAD)),
            format!("{start}{}\r\n", "X: y\r\n".repeat(MOST_HEADERS)),
            format!("{start}Content-Length: {}\r\n\r\nspeed = 2", MOST_BODY + 1),
            format!("{start}Content-Length: 9\r\nContent-Length: 9\r\n\r\nspeed = 2"),
            format!("{start}Content-Length: -9\r\n\r\nspeed = 2"),
            format!("{start}Transfer-Encoding: chunked\r\n\r\n9\r\nspeed = 2\r\n0\r\n\r\n"),
            format!("{start}no colon here\r\n\r\n"),
            "GET\r\n\r\n".into(),
            "\r\n\r\n".into(),
        ] {
            assert_eq!(send(&link, &raw), "", "{}", raw.chars().take(200).collect::<String>());
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn a_silent_or_dripping_client_holds_nobody_up_and_is_let_go() {
        let link = link();
        let host = link.room.address.host();
        let silent = TcpStream::connect(&host).unwrap();
        let mut dripping = TcpStream::connect(&host).unwrap();
        let began = Instant::now();
        let state = ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(state.starts_with("HTTP/1.1 200 ") && began.elapsed() < PATIENCE / 2);
        while began.elapsed() < PATIENCE * 2 && dripping.write_all(b"x").is_ok() {
            std::thread::sleep(PATIENCE / 20);
        }
        assert!(began.elapsed() < PATIENCE * 2, "a client that never finishes is still connected");
        silent.set_read_timeout(Some(PATIENCE)).unwrap();
        assert!(matches!((&silent).read(&mut [0; 8]), Ok(0) | Err(_)));
        assert!(began.elapsed() < PATIENCE * 2);
    }

    #[test]
    fn a_crowd_of_silent_clients_is_kept_small() {
        let link = link();
        let host = link.room.address.host();
        let crowd: Vec<_> = (0..MOST_VISITORS * 3).map(|_| TcpStream::connect(&host).unwrap()).collect();
        let begun = Instant::now();
        while link.room.visitors.load(Ordering::SeqCst) < MOST_VISITORS && begun.elapsed() < PATIENCE {
            std::thread::yield_now();
        }
        assert_eq!(link.room.visitors.load(Ordering::SeqCst), MOST_VISITORS);
        drop(crowd);
        while !ask(&link, "GET", "state", "", "").starts_with("HTTP/1.1 200 ") {
            assert!(begun.elapsed() < PATIENCE * 3, "nobody gets in after a crowd");
        }
    }

    #[test]
    fn only_our_page_keeps_it_open_and_closing_it_frees_the_port() {
        let link = link();
        let long_ago = Instant::now().checked_sub(IDLE * 2).unwrap();
        *lock(&link.room.used) = long_ago;
        let host = link.room.address.host();
        send(&link, &format!("GET /state HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        ask(&link, "GET", "state", "Origin: https://evil.example\r\n", "");
        assert!(link.idle());
        ask(&link, "GET", "state", &from_ours(&link), "");
        assert!(!link.idle());
        drop(link);
        let begun = Instant::now();
        while TcpStream::connect(&host).is_ok() {
            assert!(begun.elapsed() < PATIENCE, "still listening after it was closed");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_link_on_another_page_changes_nothing() {
        let link = link();
        for to in ["set?speed=0.5", "do?starts=true", "enter"] {
            assert!(is_refused(&ask(&link, "GET", to, "", ""), "404"), "{to}");
        }
        for to in ["set", "do", "enter"] {
            assert!(is_refused(&ask(&link, "POST", to, "", "speed = 2\nstarts = true"), "403"), "{to}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn other_websites_are_turned_away_even_with_every_key() {
        let link = link();
        let (host, shelf) = (link.room.address.host(), link.room.shelf.clone());
        let port = link.room.address.port;
        let twice = from_ours(&link).repeat(2);
        for headers in [
            "Origin: https://evil.example\r\n",
            "Origin: https://rephlexzero.github.io\r\n",
            "Origin: null\r\n",
            "Origin: http://127.0.0.1\r\n",
            &format!("Origin: https://127.0.0.1:{port}\r\n"),
            &format!("Origin: http://localhost:{port}\r\n"),
            &format!("Origin: http://127.0.0.1:{port}.evil.example\r\n"),
            "Origin:\r\n",
            &twice,
        ] {
            for (method, to) in [("GET", "state"), ("POST", "set"), ("OPTIONS", "set"), ("POST", "do")] {
                let reply = ask(&link, method, to, headers, "speed = 2");
                assert!(is_refused(&reply, "403"), "{headers} {method} {to}: {reply}");
            }
            let page = format!("GET /{shelf}/ HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n");
            assert!(is_refused(&send(&link, &page), "403"), "{headers}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn the_ticket_in_the_address_works_once_and_opens_nothing_else() {
        let link = link();
        let ticket = ticket(&link);
        for to in ["state", "", "index.html"] {
            let host = link.room.address.host();
            let reply = send(&link, &format!("GET /{ticket}/{to} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
            assert!(is_refused(&reply, "404"), "{to}: {reply}");
        }
        for wrong in ["", &ticket[1..], &link.room.shelf, &link.room.address.token] {
            assert!(is_refused(&enter(&link, wrong), "404"), "{wrong}");
        }
        let let_in = enter(&link, &ticket);
        assert!(let_in.ends_with(&format!("\r\n\r\n{}", link.room.address)), "{let_in}");
        assert!(is_refused(&enter(&link, &ticket), "404"), "somebody who saw the address gets in later");
    }

    #[test]
    fn the_key_to_the_page_is_not_the_key_to_the_settings() {
        let link = link();
        let (host, shelf) = (link.room.address.host(), link.room.shelf.clone());
        let get = |path: &str| send(&link, &format!("GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(get(&format!("/{shelf}/")).starts_with("HTTP/1.1 200 "));
        for path in [
            format!("/{shelf}/state"),
            format!("/{shelf}"),
            format!("/{shelf}/../{shelf}/"),
            format!("/{}/", link.room.address.token),
            "/index.html".into(),
        ] {
            assert!(is_refused(&get(&path), "404"), "{path}");
        }
        assert_eq!(link.wishes().count(), 0);
    }

    #[test]
    fn every_answer_carries_the_rules_of_the_page() {
        let link = link();
        let (host, shelf) = (link.room.address.host(), link.room.shelf.clone());
        let reply = send(&link, &format!("GET /{shelf}/ HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        for rule in [
            "default-src 'none';",
            "script-src 'self' 'wasm-unsafe-eval';",
            "connect-src 'self';",
            "frame-ancestors 'none'\r\n",
            "Content-Type: text/html; charset=utf-8\r\n",
            "Cache-Control: no-store\r\n",
            "Referrer-Policy: same-origin\r\n",
            "Cross-Origin-Resource-Policy: same-origin\r\n",
        ] {
            assert!(reply.contains(rule), "{rule} is missing from {reply}");
        }
        assert!(!page::RULES.contains("unsafe-inline") && !page::RULES.contains("'unsafe-eval'"));
    }

    #[test]
    fn the_page_is_given_the_state_and_a_ticket_but_never_the_key() {
        let link = link();
        let page = link.page();
        let (site, hash) = page.split_once('#').unwrap();
        assert_eq!(site, format!("http://{}/{}/", link.room.address.host(), link.room.shelf));
        assert!(hash.bytes().all(|b| b.is_ascii_alphanumeric() || b"=&.-_".contains(&b)), "{hash}");
        let told: Vec<_> = pairs(hash).collect();
        assert_eq!(told[0].0, MARK);
        assert_eq!(Address::parse(told[0].1).unwrap().token, ticket(&link));
        assert!(told.contains(&("speed", "1")) && told.contains(&("update", "none")));
        assert!(!page.contains(&link.room.address.token));
    }

    #[test]
    fn every_link_has_its_own_keys() {
        let keys = |l: Link| [ticket(&l), l.room.shelf.clone(), l.room.address.token.clone()];
        let all: std::collections::BTreeSet<_> = [keys(link()), keys(link())].concat().into_iter().collect();
        assert_eq!(all.len(), 6);
        let (a, b) = (all.first().unwrap(), all.last().unwrap());
        assert!(same_secret(a, a) && !same_secret(a, b) && !same_secret("", a) && !same_secret(a, ""));
    }

    #[test]
    fn the_page_finds_the_app_again_after_an_update() {
        let before = link();
        let kept = format!("{} {}", before.room.address, before.room.shelf);
        let Before::Here { address, shelf } = read_kept(&kept) else {
            panic!("{kept} was not understood");
        };
        assert_eq!((&address, &shelf), (&before.room.address, &before.room.shelf));
        let website = format!("{} https://rephlexzero.github.io/pitterpat/", before.room.address);
        assert!(matches!(read_kept(&website), Before::OnTheWebsite));
        for junk in ["", "a", "1.2.3 b", &format!("{address} ../.."), &format!("{address} ")] {
            assert!(matches!(read_kept(junk), Before::Nothing), "{junk}");
        }
    }
}
