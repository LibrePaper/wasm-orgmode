//! Renderer exports, optional text provenance and the Lezer tree.
//!
//! Each one wraps the shared implementation in `wasm_helpers::abi`.
//! They are written out rather than generated because a `#[no_mangle]` export
//! has to be compiled into the `cdylib` that ships and cannot be inherited from
//! a dependency -- and because signatures you can read beat a macro
//! that writes them and reports its errors somewhere else.
//!
//! `set_today` is accepted and, for now, unused: Org has dates, but nothing
//! rendered here is relative to today yet. `set_asset_url` is used: Org
//! produces HTML a browser will fetch from, so its images are pointed at what
//! the host says is there. A renderer that needs neither still exports both,
//! so that one loader drives every renderer without first asking which it has.

use wasm_helpers::abi;
use wasm_helpers::diagnostic::Compiled;

/// What this module is: Org, with the host's figures resolved into it.
fn render(source: &str, title: &str) -> Compiled {
    crate::render::compile_with(source, title, &|path| abi::asset_url(path))
}

fn heading(source: &str) -> String {
    crate::render::title_of(source)
}

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    abi::alloc(len)
}

/// # Safety
/// `pointer` and `len` must be exactly what a previous `alloc` returned.
#[no_mangle]
pub unsafe extern "C" fn dealloc(pointer: *mut u8, len: usize) {
    abi::dealloc(pointer, len)
}

/// # Safety
/// The pointers and lengths must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn compile(
    source: *const u8,
    source_len: usize,
    title: *const u8,
    title_len: usize,
) -> usize {
    let source = abi::text_at(source, source_len);
    let title = abi::text_at(title, title_len);
    abi::answer_compiled(render(source, title))
}

/// # Safety
/// `source` and `len` must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn title_of(source: *const u8, len: usize) -> usize {
    abi::answer(Ok(heading(abi::text_at(source, len))))
}

/// # Safety
/// `title` and `len` must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn failure_page(title: *const u8, len: usize) -> usize {
    abi::failure_page(title, len)
}

/// # Safety
/// The pointers and lengths must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn word_diff(
    old: *const u8,
    old_len: usize,
    new: *const u8,
    new_len: usize,
) -> usize {
    abi::word_diff(old, old_len, new, new_len)
}

/// # Safety
/// The pointers and lengths must describe memory written into this module.
#[no_mangle]
pub unsafe extern "C" fn add_file(
    path: *const u8,
    path_len: usize,
    body: *const u8,
    body_len: usize,
) {
    abi::add_file(path, path_len, body, body_len)
}

#[no_mangle]
pub extern "C" fn clear_files() {
    abi::clear_files()
}

/// # Safety
/// The pointers and lengths must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn set_asset_url(
    path: *const u8,
    path_len: usize,
    url: *const u8,
    url_len: usize,
) {
    abi::set_asset_url(path, path_len, url, url_len)
}

/// # Safety
/// The pointer and length must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn set_main(path: *const u8, len: usize) {
    abi::set_main(path, len)
}

/// Accepted and not yet used: nothing rendered here is relative to today.
#[no_mangle]
pub extern "C" fn set_today(year: i32, month: u32, day: u32) {
    abi::set_today(year, month, day)
}

#[no_mangle]
pub extern "C" fn output_ptr() -> *const u8 {
    abi::output_ptr()
}

#[no_mangle]
pub extern "C" fn ok() -> u32 {
    abi::ok()
}

#[no_mangle]
pub extern "C" fn output_kind() -> u32 {
    abi::output_kind()
}

#[no_mangle]
pub extern "C" fn diagnostics() -> usize {
    abi::diagnostics()
}

#[no_mangle]
pub extern "C" fn diagnostics_ptr() -> *const u8 {
    abi::diagnostics_ptr()
}

// ---- Lezer tree (spike librepaper#sm8z). The tree is a postorder u32 buffer,
// four words per node [kind, from, to, size], UTF-16 offsets, root last.

thread_local! {
    static TREE: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    static NAMES: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Parse `source` and keep its Lezer buffer. Returns the buffer length in u32 words.
///
/// # Safety
/// `source` and `len` must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn lezer_parse(source: *const u8, len: usize) -> usize {
    let tree = crate::lezer::parse_to_buffer(abi::text_at(source, len));
    TREE.with(|t| {
        *t.borrow_mut() = tree;
        t.borrow().len()
    })
}

/// Parse a chunk of a larger document (for section reuse) with TODO states the host
/// computed for the whole document: `todo` holds the values of its `#+TODO:` lines,
/// whitespace separated, `|` optional. Offsets are relative to the chunk. Returns the
/// buffer length in u32 words, like `lezer_parse`.
///
/// # Safety
/// Both pointer and length pairs must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn lezer_parse_chunk(source: *const u8, len: usize, todo: *const u8, todo_len: usize) -> usize {
    let tree = crate::lezer::parse_chunk_to_buffer(abi::text_at(source, len), abi::text_at(todo, todo_len));
    TREE.with(|t| {
        *t.borrow_mut() = tree;
        t.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn lezer_tree_ptr() -> *const u32 {
    TREE.with(|t| t.borrow().as_ptr())
}

/// The node names, newline-separated, id = line index. Returns the byte length.
#[no_mangle]
pub extern "C" fn lezer_names_len() -> usize {
    NAMES.with(|n| {
        *n.borrow_mut() = crate::lezer::names();
        n.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn lezer_names_ptr() -> *const u8 {
    NAMES.with(|n| n.borrow().as_ptr())
}

thread_local! {
    static RUNS: std::cell::RefCell<Vec<[u32; 4]>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Same result as compile. Read the sidecar before the next mapped call.
///
/// # Safety
/// The pointers and lengths must describe UTF-8 written into this module.
#[no_mangle]
pub unsafe extern "C" fn compile_with_provenance(
    source: *const u8,
    source_len: usize,
    title: *const u8,
    title_len: usize,
) -> usize {
    let source = abi::text_at(source, source_len);
    let title = abi::text_at(title, title_len);
    RUNS.with(|runs| runs.take());
    let (html, runs) = crate::render::render_with_provenance(source, title, &|path| abi::asset_url(path));
    RUNS.with(|slot| *slot.borrow_mut() = runs);
    abi::answer_compiled(Compiled::page(html))
}

/// Number of u32 words, four per emission. See render_with_provenance.
#[no_mangle]
pub extern "C" fn provenance_len() -> usize {
    RUNS.with(|runs| runs.borrow().len() * 4)
}

#[no_mangle]
pub extern "C" fn provenance_ptr() -> *const u32 {
    RUNS.with(|runs| runs.borrow().as_ptr().cast())
}
