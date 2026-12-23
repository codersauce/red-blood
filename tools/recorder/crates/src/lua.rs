//! Runs scripts with mlua, in the environment that red gives its plugins (src/plugin/lua/mod.rs), and prints what
//! comes out. A script runs in a coroutine. What it yields is printed, and the next reply goes back in.

use crate::{list, quote};
use mlua::{chunk::ChunkMode, thread::ThreadStatus, HookTriggers, Lua, LuaOptions, LuaSerdeExt, MultiValue, StdLib, Table, Value, VmState};
use serde_json::{json, Value as Json};
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};

const HEAP_LIMIT: usize = 64 * 1024 * 1024;
const TURN_LIMIT: usize = 2_000_000;
const HOOK_INTERVAL: u32 = 500;

/// A name, the script, and the replies to what it yields.
fn scripts() -> Vec<(&'static str, String, Vec<Json>)> {
    let mut all: Vec<(&str, String, Vec<Json>)> = Vec::new();
    let mut add = |name, script: &str| all.push((name, script.to_string(), vec![]));

    // Values, both ways
    add("nothing", "return");
    add("simple values", "return nil, true, false, 1, -1, 1.0, 0.1, 1e300, 'text', ''");
    add("integer limits", "return math.maxinteger, math.mininteger, math.maxinteger + 1, 2^53, 7 // 2, 7 / 2, 7 % -3");
    add("not finite", "return 1/0");
    add("not a number", "return 0/0");
    add("negative zero", "return -0.0");
    add("list", "return {1, 'two', {3}}");
    add("record", "return {b = 1, a = 2, c = {d = true}}");
    add("empty table", "return {}");
    add("empty array", "return red.array()");
    add("array from a table", "return red.array({1, 2})");
    add("null", "return red.json.null, {red.json.null}");
    add("null is not nil", "return red.json.null == nil, type(red.json.null), not red.json.null");
    add("hole", "local t = {1, 2, 3}; t[2] = nil; return t");
    add("list with a name", "return {1, 2, x = 3}");
    add("number as a key", "return {[10] = 1}");
    add("boolean as a key", "return {[true] = 1}");
    add("cycle", "local t = {}; t.t = t; return t");
    add("same table twice", "local t = {1}; return {t, t}");
    add("63 levels", "local t = {}; for _ = 1, 62 do t = {t} end; return t");
    add("65 levels", "local t = {}; for _ = 1, 64 do t = {t} end; return t");
    add("function", "return print, function() end");
    add("function in a table", "return {f = function() end}");
    add("coroutine", "return coroutine");
    add("text that isn't UTF-8", "return '\\xff'");
    add("name that isn't UTF-8", "return {['\\xff'] = 1}");
    add("text with a zero byte", "return 'a\\0b', #'a\\0b'");
    add("unicode", "return 'é世👩', utf8.len('é世👩'), utf8.char(228, 8364)");

    // JSON
    add("decode", r#"return red.json.decode('{"b":[1,2.0,-3e2,"x\\u00e9\\n",null,true],"a":{}}')"#);
    add("decode empty containers", r#"local v = red.json.decode('[[],{}]'); return v, #v"#);
    add("decode big numbers", r#"return red.json.decode('[9223372036854775807, 9223372036854775808, 18446744073709551616, 1e400]')"#);
    add("decode numbers", r#"return red.json.decode('[9223372036854775807, -9223372036854775808, 0.1, -0, -0.0, 1E3, 9223372036854775808]')"#);
    add("decode surrogates", r#"return red.json.decode('"\\ud83d\\udc69"')"#);
    add("decode half a surrogate", r#"return red.json.decode('"\\ud83d"')"#);
    add("decode the same name twice", r#"return red.json.decode('{"a":1,"a":2}')"#);
    add("decode nonsense", "return red.json.decode('{a:1}')");
    add("decode too little", "return red.json.decode('[1,')");
    add("decode too much", "return red.json.decode('1 2')");
    add("decode nothing", "return red.json.decode('')");
    add("decode deep", "return #red.json.decode(string.rep('[', 100) .. string.rep(']', 100))");
    add("decode too deep", "return #red.json.decode(string.rep('[', 200) .. string.rep(']', 200))");
    add("decode a number", "return red.json.decode(5)");
    add("decode without a text", "return red.json.decode()");
    add("encode", r#"return red.json.encode({b = 1, a = {1, 2.0, 0.1}, c = "x\n\"\\é\1", d = red.json.null, e = {}, f = red.array()})"#);
    add("encode numbers", "return red.json.encode({1e15, 1e16, 1e21, 1e-7, 123456789.125, 2^63, -0.0, 5 // 1})");
    add("encode simple values", "return red.json.encode(1), red.json.encode('a'), red.json.encode(nil), red.json.encode(true)");
    add("encode a function", "return red.json.encode({f = print or error})");
    add("encode a cycle", "local t = {}; t[1] = t; return red.json.encode(t)");
    add("encode while sorting", "local t = {{2}, {1}}; table.sort(t, function(a, b) return red.json.encode(a) < red.json.encode(b) end); return t");
    add("decode while replacing", "return (string.gsub('[1] [2]', '%[%d%]', function(s) return red.json.decode(s)[1] * 10 end))");

    // The language and the libraries
    add("globals", "local names = {}; for name in pairs(_ENV) do names[#names + 1] = name end; table.sort(names); return names");
    add("no other globals", "return os, io, debug, load, pcall, setmetatable, rawset, coroutine, package, collectgarbage");
    add("libraries", "local names = {}; for _, library in ipairs({'math', 'table', 'string', 'utf8'}) do for name in pairs(_ENV[library]) do names[#names + 1] = library .. '.' .. name end end; table.sort(names); return names");
    add("version", "return _VERSION");
    add("numbers as texts", "return tostring(1), tostring(1.0), tostring(0.1), tostring(1e15), tostring(1e16), tostring(1e100), tostring(-0.0), tostring(3.14159265358979), 1 .. '', 2^53 .. ''");
    add("texts as numbers", "return tonumber('0x10'), tonumber('1e1'), tonumber(' 5 '), tonumber('5x'), tonumber('z', 36), tonumber('1_0'), '10' + 5, '3' * '4'");
    add("format", "return string.format('%5d|%-5s|%05.1f|%x|%q|%s|%%|%g|%i', 42, 'ab', 3.14159, 255, 'a\\nb\"', nil, 1e20, 3)");
    add("format a fraction as an integer", "return string.format('%d', 1.5)");
    add("patterns", "return ('key = value'):match('^(%w+)%s*=%s*(%w+)$'), ('a,b,,c'):gsub(',', ';'), ('x'):rep(3, '-'), ('hello'):find('l+'), ('f(a(b)c)d'):match('%b()'), ('THE (quick) fox'):find('%((%a+)%)')");
    add("gmatch", "local words = {}; for word in ('one two  three'):gmatch('%a+') do words[#words + 1] = word end; return words");
    add("substrings", "return ('hello'):sub(-3), ('hello'):sub(2, 3), ('hello'):sub(0), ('hello'):byte(1, -1)");
    add("sort", "local t = {5, 2, 8, 1}; table.sort(t, function(a, b) return a > b end); return t, table.concat(t, ','), select('#', table.unpack(t))");
    add("sort with a wrong order", "local t = {3, 1, 2, 5, 4, 9, 7, 8, 6, 0}; table.sort(t, function() return true end); return t");
    add("goto and attributes", "local n <const> = 3; local i = 0; ::top:: i = i + 1; if i < n then goto top end; return i");
    add("length and concat", "local t = {}; for i = 1, 100 do t[i] = i end; return #t, #table.concat(t)");
    add("print is missing", "print('x')");

    // Errors
    add("error with a text", "error('boom')");
    add("error with level 0", "error('boom', 0)");
    add("error with level 2", "local function f() error('boom', 2) end\nf()");
    add("error with a table", "error({message = 'boom'})");
    add("error with nothing", "error()");
    add("error with a number", "error(5)");
    add("assert", "assert(false)");
    add("assert with a message", "assert(nil, 'no value')");
    add("assert with values", "return assert(1, 2, 3)");
    add("calling nil", "local t = {}\nt.missing()");
    add("calling a global that's nil", "missing()");
    add("indexing nil", "local a\nreturn a.b.c");
    add("arithmetic on a text", "return 'abc' + 1");
    add("arithmetic on nil", "local t = {}; return t.x + 1");
    add("comparing", "return 1 < 'a'");
    add("concatenating a table", "return 'a' .. {}");
    add("wrong argument", "return ('x'):rep({})");
    add("error deep down", "local function a() error('deep') end\nlocal function b() a() end\nlocal function c() b() end\nc()");
    add("error in a sort function", "table.sort({3, 2, 1}, function() error('in sort') end)");
    add("syntax error", "local = 5");
    add("unfinished", "if true then");
    add("unfinished text", "return 'abc");
    add("binary code", "\x1bLua");
    add("changing a constant", "local x <const> = 1; x = 2");
    add("endless recursion", "local function f() return 1 + f() end; return f()");
    add("a long message", "error(string.rep('x', 2000))");
    add("a message that isn't UTF-8", "error('\\xff\\xfe')");

    // Limits
    add("endless loop", "while true do end");
    add("endless loop in a function", "local function f() while true do end end; f()");
    add("just within the limit", "local n = 0; for i = 1, 900000 do n = n + i end; return n");
    add("beyond the limit", "local n = 0; for i = 1, 2100000 do n = n + i end; return n");
    add("too much memory in one text", "return #string.rep('x', 100000000)");
    add("too much memory in small parts", "local t = {}; for i = 1, 100000 do t[i] = string.rep('x', 1000) .. i end; return #t");
    add("a lot of memory again and again", "local n = 0; for i = 1, 50 do n = n + #string.rep('x', 10000000) end; return n");
    // Nothing counts the steps inside a pattern. With 30 instead of 18 this takes many seconds.
    add("a slow pattern", "return ('a'):rep(18):find(('a?'):rep(18) .. ('a'):rep(18))");

    // Turns: `ask` yields, and returns the reply.
    let mut turns = |name, script: &str, replies: Vec<Json>| all.push((name, script.to_string(), replies));
    turns("one question", "return ask('name', 1, {2}), 'end'", vec![json!("reply")]);
    turns("three questions", "local a = ask('a'); local b = ask('b', a); return a, b, ask('c')", vec![json!(1), json!({"x": [1.5, null]}), json!([])]);
    turns("reply with nothing", "local a = ask('a'); return a == nil, type(a)", vec![Json::Null]);
    turns("a callback", "return ask('start', function() return 1 end, 'after')", vec![json!(true)]);
    turns("error after a question", "ask('a'); error('later')", vec![json!(1)]);
    turns("many questions", "local n = 0; for i = 1, 5 do n = n + ask('add', i) end; return n", vec![json!(1), json!(2), json!(3), json!(4), json!(5)]);
    turns("question while sorting", "table.sort({3, 2, 1}, function(a, b) return ask('less', a, b) end)", vec![json!(true)]);
    turns("each turn has its own limit", "for _ = 1, 4 do for i = 1, 700000 do end; ask('next') end; return 'done'", vec![json!(1), json!(1), json!(1), json!(1)]);
    turns("questions don't reset a turn", "for i = 1, 2100000 do end; ask('never')", vec![json!(1)]);
    all
}

/// How long a pattern keeps Lua busy, although red stops a script after 2,000,000 instructions.
pub fn show_slow_pattern() {
    for n in [20, 22, 24, 26] {
        let (lua, spent) = limited_state();
        let script = format!("return ('a'):rep({n}):find(('a?'):rep({n}) .. ('a'):rep({n}))");
        let began = std::time::Instant::now();
        let results = run(&lua, &spent, &environment(&lua), &script, &[]);
        println!("{n} letters: {:?}, {}", began.elapsed(), results[0]);
    }
}

pub fn record() {
    for (name, script, replies) in scripts() {
        let (lua, spent) = limited_state();
        let environment = environment(&lua);
        let results = run(&lua, &spent, &environment, &script, &replies);
        // Whatever happened before, the same state has to work afterwards.
        let after = run(&lua, &spent, &environment, "return 'alive'", &[]);
        assert_eq!(after, vec![r#"{"values":["alive"],"finished":true}"#], "{name}");
        println!(
            r#"{{"name":{},"script":{},"replies":{},"results":{}}}"#,
            quote(name), quote(&script), Json::Array(replies), list(results),
        );
    }
}

fn run(lua: &Lua, spent: &AtomicUsize, environment: &Table, script: &str, replies: &[Json]) -> Vec<String> {
    let chunk = lua.load(script).set_name("@test.lua").set_mode(ChunkMode::Text).set_environment(environment.clone());
    let function = match chunk.into_function() {
        Ok(function) => function,
        Err(error) => return vec![failure(&error)],
    };
    let thread = lua.create_thread(function).unwrap();
    let (mut results, mut replies) = (Vec::new(), replies.iter());
    let mut arguments = MultiValue::new();
    loop {
        spent.store(0, Ordering::Relaxed);
        match thread.resume::<MultiValue>(arguments) {
            Err(error) => {
                results.push(failure(&error));
                return results;
            }
            Ok(values) => {
                let finished = thread.status() == ThreadStatus::Finished;
                let shown = values.into_iter().map(|value| show(lua, value));
                results.push(format!(r#"{{"values":{},"finished":{finished}}}"#, list(shown)));
                let reply = if finished { None } else { replies.next() };
                let Some(reply) = reply else { return results };
                arguments = match reply {
                    Json::Null => MultiValue::new(),
                    reply => MultiValue::from_vec(vec![lua.to_value(reply).unwrap()]),
                };
            }
        }
    }
}

/// The message as red shows it, and the traceback that mlua puts below it. An address differs in each run.
fn failure(error: &mlua::Error) -> String {
    let mut message = error.to_string();
    if let Some(at) = message.find("0x") {
        let digits = message[at + 2..].find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(message.len() - at - 2);
        message.replace_range(at..at + 2 + digits, "ADDRESS");
    }
    format!(r#"{{"error":{}}}"#, quote(&message))
}

/// JSON, except that a value which red refuses to take becomes `{"refused": message}` and a function `{"function": true}`.
fn show(lua: &Lua, value: Value) -> String {
    if value.is_function() {
        return r#"{"function":true}"#.into();
    }
    match decode(lua, value, &mut Vec::new()) {
        Ok(value) => value.to_string(),
        Err(message) => format!(r#"{{"refused":{}}}"#, quote(&message)),
    }
}

/// `Decode` in red's src/plugin/lua/value.rs, with red's messages. The path to the value is written before them.
fn decode(lua: &Lua, value: Value, path: &mut Vec<*const std::ffi::c_void>) -> Result<Json, String> {
    Ok(match value {
        Value::Nil => Json::Null,
        Value::LightUserData(p) if p.0.is_null() => Json::Null,
        Value::Boolean(v) => json!(v),
        Value::Integer(v) => json!(v),
        Value::Number(v) if v.is_finite() => json!(v),
        Value::String(v) => json!(v.to_str().map_err(|error| error.to_string())?.to_string()),
        Value::Table(table) => {
            let pointer = table.to_pointer();
            if path.contains(&pointer) {
                return Err("cyclic table".into());
            }
            if path.len() >= 64 {
                return Err("table nesting exceeds 64 levels".into());
            }
            path.push(pointer);
            let decoded = decode_table(lua, table, path)?;
            path.pop();
            decoded
        }
        other => return Err(format!("cannot pass {} as editor data", other.type_name())),
    })
}

fn decode_table(lua: &Lua, table: Table, path: &mut Vec<*const std::ffi::c_void>) -> Result<Json, String> {
    let length = table.raw_len();
    if length > 0 || table.metatable() == Some(lua.array_metatable()) {
        let mut items = Vec::new();
        for i in 1..=length {
            let value: Value = table.raw_get(i).unwrap();
            if value.is_nil() {
                return Err(format!("array has a hole at {i}"));
            }
            items.push(decode(lua, value, path).map_err(|message| format!("item [{i}]: {message}"))?);
        }
        for pair in table.pairs::<Value, Value>() {
            if !matches!(pair.unwrap().0, Value::Integer(i) if i > 0 && i as usize <= length) {
                return Err("expected a dense array".into());
            }
        }
        return Ok(Json::Array(items));
    }
    let mut fields = std::collections::BTreeMap::new();
    for pair in table.pairs::<Value, Value>() {
        let (key, value) = pair.unwrap();
        let Value::String(name) = key else { return Err("record keys must be strings".into()) };
        let name = name.to_str().map_err(|error| error.to_string())?.to_string();
        let value = decode(lua, value, path).map_err(|message| format!("field {name}: {message}"))?;
        fields.insert(name, value);
    }
    Ok(Json::Object(fields.into_iter().collect()))
}

fn limited_state() -> (Lua, Arc<AtomicUsize>) {
    let libraries = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::COROUTINE;
    let lua = Lua::new_with(libraries, LuaOptions::default()).unwrap();
    lua.set_memory_limit(HEAP_LIMIT).unwrap();
    let spent = Arc::new(AtomicUsize::new(0));
    let counter = spent.clone();
    lua.set_global_hook(HookTriggers::new().every_nth_instruction(HOOK_INTERVAL), move |_, _| {
        if counter.fetch_add(HOOK_INTERVAL as usize, Ordering::Relaxed) >= TURN_LIMIT {
            Err(mlua::Error::runtime("Lua instruction budget exhausted"))
        } else {
            Ok(VmState::Continue)
        }
    })
    .unwrap();
    (lua, spent)
}

/// `base_environment` in red's src/plugin/lua/mod.rs, with `red.array`, `red.json`, and `ask`.
fn environment(lua: &Lua) -> Table {
    let environment = lua.create_table().unwrap();
    for name in [
        "assert", "error", "ipairs", "pairs", "next", "select", "tonumber", "tostring", "type", "rawequal", "rawget",
        "math", "table", "string", "utf8", "_VERSION",
    ] {
        environment.set(name, lua.globals().get::<Value>(name).unwrap()).unwrap();
    }
    let (red, json) = (lua.create_table().unwrap(), lua.create_table().unwrap());
    let array = lua.create_function(|lua, table: Option<Table>| {
        let table = match table {
            Some(table) => table,
            None => lua.create_table()?,
        };
        table.set_metatable(Some(lua.array_metatable()))?;
        Ok(table)
    });
    let to_json = lua.create_function(|lua, value: Value| {
        decode(lua, value, &mut Vec::new()).map(|value| value.to_string()).map_err(mlua::Error::runtime)
    });
    let from_json = lua.create_function(|lua, text: String| {
        let value: Json = serde_json::from_str(&text).map_err(mlua::Error::external)?;
        lua.to_value(&value)
    });
    json.set("null", lua.null()).unwrap();
    json.set("encode", to_json.unwrap()).unwrap();
    json.set("decode", from_json.unwrap()).unwrap();
    red.set("array", array.unwrap()).unwrap();
    red.set("json", json).unwrap();
    environment.set("red", red).unwrap();
    let coroutine: Table = lua.globals().get("coroutine").unwrap();
    environment.set("ask", coroutine.get::<Value>("yield").unwrap()).unwrap();
    environment
}

/// A script, and the modules it can load. A module that starts with `!` can't be read, and the rest is the error.
fn importing_scripts() -> Vec<(&'static str, &'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        ("a module", "local m = require('m'); return m.name, m", vec![("m", "return {name = 'm'}")]),
        ("a module in a folder", "return require('a.b_2')", vec![("a.b_2", "return 'nested'")]),
        ("a module loads modules", "return require('a')", vec![("a", "return require('b') .. 'a'"), ("b", "return require('c') .. 'b'"), ("c", "return 'c'")]),
        ("loaded once", "local a, b = require('m'), require('m'); a.n = 1; return b.n, a == b, count", vec![("m", "count = (count or 0) + 1; return {}")]),
        ("the same globals", "x = 1; require('m'); return x, y", vec![("m", "y = x + 1; x = 5; return true")]),
        ("red is there already", "return require('red') == red, #require('red').array()", vec![]),
        ("a module returns false", "local a = require('m'); return a, require('m'), n", vec![("m", "n = (n or 0) + 1; return false")]),
        ("a module returns several values", "return require('m')", vec![("m", "return 1, 2, 3")]),
        ("a module returns nothing", "return require('m')", vec![("m", "local x = 1")]),
        ("a module returns nil", "return require('m')", vec![("m", "return nil")]),
        ("a module gets no arguments", "return require('m')", vec![("m", "return select('#', ...)")]),
        ("missing", "return require('m')", vec![("m", "!missing embedded module git/m.lua")]),
        ("missing in a module", "return require('a')", vec![("a", "\nreturn require('b')"), ("b", "!missing embedded module git/b.lua")]),
        ("cycle", "return require('a')", vec![("a", "return require('b')"), ("b", "return require('a')")]),
        ("a module loads itself", "return require('a')", vec![("a", "return require('a')")]),
        ("syntax error", "return require('m')", vec![("m", "return 1 +")]),
        ("error", "return require('m')", vec![("m", "local x\n\nreturn x.y")]),
        ("error in a function of a module", "local m = require('m')\nm.f()", vec![("m", "local m = {}\nfunction m.f()\n  error('late')\nend\nreturn m")]),
        ("binary code", "return require('m')", vec![("m", "\x1bLua")]),
        ("a name that's a number", "return require(5)", vec![("5", "return 'five'")]),
        ("a name that's a table", "return require({})", vec![]),
        ("without a name", "return require()", vec![]),
        ("a name that isn't UTF-8", "return require('\\xff')", vec![]),
        ("closed", "closing.closed = true; return require('m')", vec![("m", "return 1")]),
        ("closed, but loaded before", "local a = require('m'); closing.closed = true; return a, require('m')", vec![("m", "return 1")]),
        ("endless loop in a module", "return require('m')", vec![("m", "while true do end")]),
        ("the limit counts all modules", "for i = 1, 700000 do end; require('a'); require('b')", vec![("a", "for i = 1, 700000 do end; return 1"), ("b", "for i = 1, 700000 do end; return 1")]),
        ("too much memory in a module", "return require('m')", vec![("m", "return string.rep('x', 100000000)")]),
        ("encode a function, as red reports it", "return red.json.encode({a = {1, print or error}})", vec![]),
        ("encode a cycle, as red reports it", "local t = {}; t[1] = t; return red.json.encode(t)", vec![]),
    ]
}

/// `require` in red's src/plugin/lua/source.rs, while a plugin gets loaded. `closing` is what red calls the gate.
pub fn record_modules() {
    for (name, script, modules) in importing_scripts() {
        let (lua, spent) = limited_state();
        let environment = environment(&lua);
        let red: Table = environment.get("red").unwrap();
        let encode = lua.create_function(|lua, value: Value| {
            decode(lua, value, &mut Vec::new())
                .map(|value| value.to_string())
                .map_err(|message| mlua::Error::external(anyhow::anyhow!(message)))
        });
        red.get::<Table>("json").unwrap().set("encode", encode.unwrap()).unwrap();
        let sources = modules.iter().map(|(name, source)| (name.to_string(), source.to_string())).collect();
        install_require(&lua, &environment, &red, sources);
        let results = run(&lua, &spent, &environment, script, &[]);
        let modules = modules.iter().map(|(name, source)| (name.to_string(), json!(source)));
        println!(
            r#"{{"name":{},"script":{},"modules":{},"results":{}}}"#,
            quote(name), quote(script), Json::Object(modules.collect()), list(results),
        );
    }
}

fn install_require(lua: &Lua, environment: &Table, red: &Table, sources: std::collections::BTreeMap<String, String>) {
    let cache = lua.create_table().unwrap();
    cache.set("red", red.clone()).unwrap();
    let gate = lua.create_table().unwrap();
    let (closed, module_environment) = (gate.clone(), environment.clone());
    let loading = std::sync::Mutex::new(std::collections::HashSet::new());
    let require = lua.create_function(move |lua, name: String| {
        let previous: Value = cache.raw_get(name.as_str())?;
        if !previous.is_nil() {
            return Ok(previous);
        }
        if closed.get::<bool>("closed")? {
            return Err(mlua::Error::runtime(format!("require {name:?} at module load time")));
        }
        {
            let mut stack = loading.lock().unwrap();
            if stack.len() >= 32 || !stack.insert(name.clone()) {
                return Err(mlua::Error::runtime(format!("cyclic or too deep import of {name:?}")));
            }
        }
        let loaded = (|| {
            let source = &sources[&name];
            if let Some(message) = source.strip_prefix('!') {
                return Err(mlua::Error::external(anyhow::anyhow!(message.to_string())));
            }
            let chunk = lua.load(source).set_name(format!("@git/{name}.lua")).set_mode(ChunkMode::Text);
            let result: Value = chunk.set_environment(module_environment.clone()).eval()?;
            if result.is_nil() {
                return Err(mlua::Error::runtime(format!("module {name:?} must return a value")));
            }
            cache.raw_set(name.as_str(), result.clone())?;
            Ok(result)
        })();
        loading.lock().unwrap().remove(&name);
        loaded
    });
    environment.set("require", require.unwrap()).unwrap();
    environment.set("closing", gate).unwrap();
}

/// How long mlua needs for one turn, and for a value of 2,000 lines as a plugin draws them, each way.
pub fn show_speed() {
    let (lua, spent) = limited_state();
    let environment = environment(&lua);
    let load = |script: &str| lua.load(script).set_environment(environment.clone()).into_function().unwrap();

    let thread = lua.create_thread(load("while true do ask({name = 'row', line = 1}) end")).unwrap();
    show_time("a turn with a small record", 100_000, || {
        spent.store(0, Ordering::Relaxed);
        let value: Value = thread.resume(1).unwrap();
        decode(&lua, value, &mut Vec::new()).unwrap();
    });
    let lines = "local t = {}; for i = 1, 2000 do t[i] = {text = 'line ' .. i, style = 'comment', column = i} end; return t";
    spent.store(0, Ordering::Relaxed);
    let value: Value = load(lines).call(()).unwrap();
    show_time("2,000 lines from Lua", 200, || {
        decode(&lua, value.clone(), &mut Vec::new()).unwrap();
    });
    let data = decode(&lua, value.clone(), &mut Vec::new()).unwrap();
    show_time("2,000 lines to Lua", 200, || {
        lua.to_value(&data).unwrap();
    });
    show_time("2,000 lines to JSON", 200, || {
        spent.store(0, Ordering::Relaxed);
        load("return red.json.encode(...)").call::<Value>(value.clone()).unwrap();
    });
}

/// The best of ten rounds.
fn show_time(name: &str, times: u32, mut work: impl FnMut()) {
    let best = (0..10).map(|_| {
        let began = std::time::Instant::now();
        (0..times).for_each(|_| work());
        began.elapsed() / times
    });
    println!("{name}: {:?}", best.min().unwrap());
}
