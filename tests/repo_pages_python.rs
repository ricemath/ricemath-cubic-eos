//! Repository tests that start python3 over `tools/check_pages.py`. They are not in the crate package.
mod tool_present;

#[test]
fn given_rust_only_function_docs_when_checked_then_other_languages_need_no_stub() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_pages.py");
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy, sys, tempfile
from pathlib import Path
api = runpy.run_path(sys.argv[1])
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    (root / 'src').mkdir()
    (root / 'docs/pages').mkdir(parents=True)
    (root / 'go').mkdir()
    (root / 'src/lib.rs').write_text('pub mod model;')
    (root / 'src/model.rs').write_text('pub fn ph_flash() {}')
    (root / 'src/float.rs').write_text('')
    shared = api['LANGUAGES'] + '\n\n'
    entry = '### ph_flash\n**In plain words:** Finds temperature.\n\n'
    entry += '\n\n'.join('**' + label + ':** Valid.' for label in api['LABELS'][1:])
    entry += '\n\n**Availability:** Rust only.\n\n'
    footer = '\n\n' + api['FOOTER']
    (root / 'docs/pages/functions.md').write_text(shared + entry + footer)
    (root / 'README.md').write_text(shared + entry + '## Release notes\n' + footer)
    (root / 'go/README.md').write_text(shared + '## Release notes\n' + footer)
    assert not api['check'](root), api['check'](root)
    (root / 'README.md').write_text(shared + '## Release notes\n' + footer)
    assert any('README.md: missing function: ph_flash' in e for e in api['check'](root))
    (root / 'README.md').write_text(shared + entry + '## Release notes\n' + footer)
    ref = root / 'docs/pages/functions.md'
    ref.write_text(ref.read_text().replace('**Availability:** Rust only.', ''))
    assert any('go/README.md: missing function: ph_flash' in e for e in api['check'](root))
",
        ])
        .arg(script)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given a Rust-only extension, when user pages are checked, then other languages keep their API.
#[test]
fn rust_only_documentation() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
m = runpy.run_path('tools/check_pages.py')
f = m['available_functions']
c = {'existing': 'Existing function.', 'pt_flash_stable': 'New Rust function.'}
assert f(c, {'pt_flash_stable'}, rust=True) == c
assert f(c, {'pt_flash_stable'}, rust=False) == {'existing': 'Existing function.'}
assert f(c, set(), rust=False) == c
assert not m['check'](m['ROOT'])
",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given Rust-only mixing rules, when pages are checked, then availability and footers agree.
#[test]
fn mixing_rule_documentation_pages() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
api = runpy.run_path('tools/check_pages.py')
root = api['ROOT']
text = (root / 'docs/pages/functions.md').read_text()
blocks = dict(api['sections'](text))
names = {'value', 'vdw_asym_params', 'huron_vidal_params',
         'wong_sandler_params', 'ln_phi_ge'}
for name in names:
    assert '**Availability:** Rust only.' in blocks[name], name
canonical = {name: api['plain_words'](blocks[name]) for name in names}
assert api['available_functions'](canonical, names, rust=True) == canonical
assert not api['available_functions'](canonical, names, rust=False)
assert not api['check'](root), api['check'](root)
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
