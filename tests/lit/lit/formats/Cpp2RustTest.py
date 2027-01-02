# Copyright (c) 2022-present INESC-ID.
# Distributed under the MIT license that can be found in the LICENSE file.

import lit.Test
import lit.util
from .._buildconfig import BUILD_DIR, CXX, CC
from .base import TestFormat
from dataclasses import dataclass
from pathlib import Path
from typing import NamedTuple, Optional
import atexit
import difflib
import functools
import json
import os
import re
import shlex
import shutil


MODELS = ("refcount", "unsafe")
PTR_RE = re.compile(r"0x[0-9a-fA-F]+")

RE_XFAIL = re.compile(r"//\s*XFAIL:\s*(.*)")
RE_PANIC_UB = re.compile(r"//\s*panic-ub\s*(?::\s*(.*))?$", re.MULTILINE)
RE_PANIC = re.compile(r"//\s*panic\s*(?::\s*(.*))?$", re.MULTILINE)
RE_NOCOMPILE = re.compile(r"//\s*no-compile\s*(?::\s*(.*))?$", re.MULTILINE)
RE_TRANS_FAIL = re.compile(r"//\s*translation-fail\s*(?::\s*(.*))?$", re.MULTILINE)
RE_NONDET = re.compile(r"//\s*nondet-result\s*(?::\s*(.*))?$", re.MULTILINE)
RE_ADDITIONAL_COMPILE_FLAGS = re.compile(
    r"//\s*ADDITIONAL_COMPILE_FLAGS:\s*(.*)$", re.MULTILINE
)


@dataclass
class TestExpectations:
    should_panic: bool = False
    should_panic_ub: bool = False
    should_not_compile: bool = False
    should_not_translate: bool = False
    is_nondet_result: bool = False
    xfail: bool = False
    fail_code: int = lit.Test.FAIL

    @classmethod
    def parse(cls, text, model):
        def matches(match):
            if match is None:
                return False
            models = match.group(1)
            if models is None or models.strip() == "":
                return True
            return model in re.split(r"\s*,\s*", models.strip())

        xfail_m = RE_XFAIL.search(text)
        xfail = xfail_m is not None and model in re.split(r"\s*,\s*", xfail_m.group(1))
        return cls(
            should_panic=matches(RE_PANIC.search(text)),
            should_panic_ub=matches(RE_PANIC_UB.search(text)),
            should_not_compile=matches(RE_NOCOMPILE.search(text)),
            should_not_translate=matches(RE_TRANS_FAIL.search(text)),
            is_nondet_result=matches(RE_NONDET.search(text)),
            xfail=xfail,
            fail_code=lit.Test.XFAIL if xfail else lit.Test.FAIL,
        )


class RunResult(NamedTuple):
    stdout: str
    stderr: str
    returncode: int


@dataclass
class TestContext:
    cc_input: Path
    is_multi: bool
    fname: str
    filepath: Path
    model: str
    tmp_dir: Path
    rs_file: Path
    expectations: TestExpectations
    extra_cxxflags: list = None
    replace_expected: bool = False
    skip_run: bool = False
    build_dir: Optional[Path] = None
    generated: Optional[str] = None
    cpp_bin: Optional[Path] = None
    rust_bin: Optional[Path] = None
    cpp_result: Optional[RunResult] = None
    rust_result: Optional[RunResult] = None

    @classmethod
    def setup(cls, test, model):
        cc_input = Path(test.getFilePath())
        is_multi = is_multi_file_test(cc_input)
        fname = cc_input.name if is_multi else cc_input.stem
        # Tests in different directories may share a file name.
        tmp_dir = get_temp_dir() / f"{cc_input.parent.name}-{fname}-{model}"

        shutil.rmtree(tmp_dir, ignore_errors=True)
        tmp_dir.mkdir(parents=True)
        source_text = load_source_text(cc_input)

        return cls(
            cc_input=cc_input,
            is_multi=is_multi,
            fname=fname,
            filepath=cc_input if is_multi else cc_input.parent,
            model=model,
            tmp_dir=tmp_dir,
            rs_file=tmp_dir / "main.rs",
            expectations=TestExpectations.parse(source_text, model),
            extra_cxxflags=parse_additional_compile_flags(source_text),
            replace_expected=bool(os.environ.get("REPLACE_EXPECTED", False)),
            skip_run=bool(os.environ.get("SKIP_RUN", False)),
        )

    def translate(self):
        exp = self.expectations
        if self.is_multi:
            build_dir, err = setup_build_dir(self.tmp_dir, self.cc_input)
            if err is not None:
                return (exp.fail_code, err)
            self.build_dir = build_dir

        cmd = cpp2rust_command(
            self.cc_input,
            self.build_dir,
            self.model,
            self.rs_file,
            self.extra_cxxflags,
        )
        out, err, returncode = lit.util.executeCommand(cmd)

        if returncode != 0 and exp.should_not_translate:
            return (lit.Test.XFAIL, "")

        if not self.rs_file.exists():
            return (
                exp.fail_code,
                "no out file (rc="
                + str(returncode)
                + ")\n"
                + "cmd: "
                + " ".join(cmd)
                + "\n"
                + "\nstderr: "
                + err
                + "\nstdout: "
                + out,
            )

        if returncode != 0:
            if exp.should_not_translate:
                return (lit.Test.XFAIL, "")
            return (exp.fail_code, "cpp2rust failed\n" + err)

        if exp.should_not_translate:
            return (exp.fail_code, "expected translation-fail but cpp2rust succeeded")

        self.generated = self.rs_file.read_text()
        return None

    def check_expected(self):
        exp = self.expectations
        # We don't care if no-compile tests have a corresponding generated file.
        if exp.should_not_compile:
            return None

        expected_file = get_expected_file(self.filepath, self.model, self.fname)
        if not expected_file.exists() and not self.replace_expected:
            return (exp.fail_code, "no expected file")

        if self.replace_expected:
            update_expected(self.generated, expected_file)

        expected = expected_file.read_text()

        if self.generated != expected:
            diff = "".join(
                difflib.unified_diff(
                    expected.splitlines(keepends=True),
                    self.generated.splitlines(keepends=True),
                    fromfile="expected",
                    tofile="generated",
                )
            )
            return (exp.fail_code, "different output\n" + diff)
        return None

    def build_cpp(self):
        exp = self.expectations
        if self.cpp_bin is not None:
            return None
        if self.build_dir is not None:
            cmd = ["cmake", "--build", str(self.build_dir)]
            _, _, rc = lit.util.executeCommand(cmd)
            if rc != 0:
                return (exp.fail_code, "cmake build failed")
            self.cpp_bin = self.build_dir / "app"
            return None

        cc = CC if self.cc_input.suffix == ".c" else CXX
        self.cpp_bin = self.tmp_dir / "cpp"
        cmd = [
            cc,
            "-o",
            str(self.cpp_bin),
            str(self.cc_input),
            "-Wno-builtin-macro-redefined",
            '-D__FILE__="' + os.path.basename(self.cc_input) + '"',
        ]
        cmd.extend(self.extra_cxxflags)
        _, _, rc = lit.util.executeCommand(cmd)
        if rc != 0:
            return (exp.fail_code, cc + " failed")
        return None

    def build_rust(self):
        exp = self.expectations

        libs = read_cargo_artifacts()
        cmd = [
            "rustc",
            "+" + read_rust_version(),
            "--edition",
            "2024",
            "main.rs",
            "-A",
            "warnings",
            "-C",
            "opt-level=0",
            "-C",
            "debug-assertions=off",  # On by default at opt-level=0
            "-C",
            "strip=symbols",
            "-C",
            "panic=abort",
            "--out-dir",
            str(self.tmp_dir),
        ]
        for lib_dir in sorted({p.parent for p in libs.values()}):
            cmd += ["-L", f"dependency={lib_dir}"]
        for crate in ("libcc2rs", "libc", "nix", "jiff"):
            cmd += ["--extern", f"{crate}={libs[crate]}"]
        _, err, returncode = lit.util.executeCommand(cmd, str(self.tmp_dir))
        if exp.should_not_compile:
            if returncode != 0:
                return (lit.Test.XFAIL, "")
            return (exp.fail_code, "expected no-compile but compiled successfully")
        if returncode != 0:
            return (exp.fail_code, "rustc failed\n" + err)

        self.rust_bin = self.tmp_dir / "main"
        return None

    def run_cpp(self):
        if self.skip_run:
            return None
        if self.cpp_result is None:
            self.cpp_result = RunResult(
                *lit.util.executeCommand(str(self.cpp_bin), str(self.tmp_dir))
            )

        if (
            not self.expectations.should_panic_ub
            and not self.expectations.is_nondet_result
            and self.cpp_result.returncode != 0
        ):
            return (
                self.expectations.fail_code,
                "C++ program returned nonzero exit code "
                + str(self.cpp_result.returncode)
                + ", non-ub tests must return 0",
            )
        return None

    def run_rust(self):
        exp = self.expectations
        if self.skip_run:
            return None
        self.rust_result = RunResult(
            *lit.util.executeCommand(str(self.rust_bin), str(self.tmp_dir))
        )

        if exp.should_panic_ub:
            err = str(self.rust_result.stderr)
            if not re.search(
                r"thread 'main' \(\d+\) panicked at", err
            ) or self.rust_result.returncode not in [-6, 101]:
                return (exp.fail_code, "expected panic\n" + err)
            return self.success_result()

        if exp.should_panic:
            err = str(self.rust_result.stderr)
            if not re.search(
                r"thread 'main' \(\d+\) panicked at", err
            ) or self.rust_result.returncode not in [-6, 101]:
                return (exp.fail_code, "expected panic\n" + err)
            return (lit.Test.XFAIL, "")

        if exp.is_nondet_result:
            return self.success_result()
        return None

    def compare(self):
        exp = self.expectations
        if self.skip_run:
            return None

        cpp = self.cpp_result
        rs = self.rust_result
        out_cpp_cmp = PTR_RE.sub("0xPTR", cpp.stdout)
        out_rs_cmp = PTR_RE.sub("0xPTR", rs.stdout)
        if (
            out_cpp_cmp != out_rs_cmp
            or cpp.returncode != rs.returncode
            or cpp.stderr != rs.stderr
        ):
            return (
                exp.fail_code,
                "different output\n" + cpp.stdout + cpp.stderr + rs.stdout + rs.stderr,
            )
        return None

    def success_result(self):
        if self.expectations.xfail:
            return (lit.Test.FAIL, "did not fail as expected")
        return (lit.Test.PASS, "")

    def finalize(self):
        shutil.rmtree(self.tmp_dir, ignore_errors=True)


class Cpp2RustTest(TestFormat):
    def __init__(self):
        os.environ["RUSTFLAGS"] = "-Awarnings"
        add_cxx_runtime_path()
        # Runs once, in the main lit process. Each test removes its own dirs,
        # so this only removes the top-level dir.
        atexit.register(shutil.rmtree, get_temp_dir(), ignore_errors=True)

    def execute(self, test, litConfig):
        contexts = []
        results = []
        for model in MODELS:
            ctx = TestContext.setup(test, model)
            if contexts:
                # Reuse the C++ binary and its output from the previous model.
                ctx.cpp_bin = contexts[-1].cpp_bin
                ctx.cpp_result = contexts[-1].cpp_result
            contexts.append(ctx)
            result = (
                ctx.translate()
                or ctx.check_expected()
                or ctx.build_cpp()
                or ctx.build_rust()
                or ctx.run_cpp()
                or ctx.run_rust()
                or ctx.compare()
                or ctx.success_result()
            )
            results.append((model, result))
        # The C++ binary lives in the first model's dir, so clean up at the end.
        for ctx in contexts:
            ctx.finalize()
        return combine_results(results)

    def getTestsInDirectory(self, testSuite, path_in_suite, litConfig, localConfig):
        source_path = Path(testSuite.getSourcePath(path_in_suite))
        if is_multi_file_test(source_path):
            yield lit.Test.Test(testSuite, path_in_suite, localConfig)
            return
        for entry in source_path.iterdir():
            if entry.name in localConfig.excludes:
                continue
            if entry.is_file() and entry.suffix in (".cpp", ".c"):
                yield lit.Test.Test(
                    testSuite, path_in_suite + (entry.name,), localConfig
                )


def combine_results(results):
    """Reports the first model that failed; otherwise XFAIL if some model failed
    as expected, and PASS if none did."""
    codes = [code for _, (code, _) in results]
    code = next(
        (c for c in codes if c.isFailure),
        lit.Test.XFAIL if lit.Test.XFAIL in codes else lit.Test.PASS,
    )
    output = "".join(
        f"{model}: {c.name}\n{out}\n"
        for model, (c, out) in results
        if c != lit.Test.PASS
    )
    return (code, output)


def read_rust_version():
    toolchain_path = os.path.join(
        os.path.dirname(__file__), "../../../../cmake/rust-toolchain.cmake"
    )
    with open(toolchain_path, "r") as f:
        for line in f:
            m = re.match(r'set\(RUST_STABLE_VERSION\s+"([^"]+)', line)
            if m:
                return m.group(1)
    raise Exception("could not find rust version in " + toolchain_path)


@functools.cache
def read_cargo_artifacts():
    libs = {}
    for crate in ("libc-dep", "libcc2rs"):
        path = BUILD_DIR / f"{crate}-target" / "artifacts.json"
        for line in path.read_text().splitlines():
            msg = json.loads(line)
            if msg.get("reason") != "compiler-artifact":
                continue
            for f in map(Path, msg["filenames"]):
                if f.suffix in (".rlib", ".so", ".dylib"):
                    libs[msg["target"]["name"]] = f
    return libs


def add_cxx_runtime_path():
    """Let the C++ programs find the libc++ that ships with the compiler."""
    out, _, rc = lit.util.executeCommand([str(CXX), "-print-file-name=libc++.so.1"])
    lib = Path(out.strip())
    # The compiler prints just the file name if it doesn't have the library
    if rc == 0 and lib.is_absolute():
        paths = [str(lib.parent), os.environ.get("LD_LIBRARY_PATH")]
        os.environ["LD_LIBRARY_PATH"] = os.pathsep.join(filter(None, paths))


def get_temp_dir():
    shm = Path("/dev/shm")
    if shm.exists() and os.access(shm, os.W_OK):
        return shm / "cpp2rust-tests"
    return Path("/tmp/cpp2rust-tests")


def is_multi_file_test(p):
    return p.is_dir() and (p / "CMakeLists.txt").exists()


def load_source_text(cc_input):
    if cc_input.is_dir():
        expectations_path = cc_input / "test.expectations"
        if not expectations_path.exists():
            return ""
        return "// " + expectations_path.read_text()
    return cc_input.read_text()


def setup_build_dir(tmp_dir, cc_input):
    build_dir = (tmp_dir / "cmake-build").resolve()
    build_dir.mkdir(parents=True, exist_ok=True)
    cmd = [
        "cmake",
        "-S",
        str(cc_input),
        "-B",
        str(build_dir),
        "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON",
    ]
    _, err, rc = lit.util.executeCommand(cmd)
    if rc != 0:
        return None, "cmake configure failed\n" + err
    return build_dir, None


def parse_additional_compile_flags(text):
    flags = []
    for m in RE_ADDITIONAL_COMPILE_FLAGS.finditer(text):
        flags.extend(shlex.split(m.group(1)))
    return flags


def cpp2rust_command(cc_input, build_dir, model, rs_file, extra_cxxflags):
    if build_dir is not None:
        return [
            "./cpp2rust/cpp2rust",
            "-dir",
            str(build_dir),
            "-model",
            model,
            "-o",
            str(rs_file),
        ]
    cmd = [
        "./cpp2rust/cpp2rust",
        "-file",
        str(cc_input),
        "-model",
        model,
        "-o",
        str(rs_file),
        f"-cxxflags=-I{cc_input.parent}",
    ]
    for flag in extra_cxxflags:
        cmd.append(f"-cxxflags={flag}")
    return cmd


def get_expected_file(filepath, model, fname):
    return filepath / "out" / model / f"{fname}.rs"


def update_expected(generated, expected_path):
    expected_path.parent.mkdir(parents=True, exist_ok=True)
    expected_path.write_text(generated)
