#!/usr/bin/env python3
"""验证文档中显式标记的独立示例；不把历史项目摘录当作完整程序。"""
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MARKER = re.compile(
    r"<!-- standalone-(example|test|project): ([\w./-]+) -->\s*"
    r"```([^\n]+)\n(.*?)^```",
    re.MULTILINE | re.DOTALL,
)


def run(command, cwd=None):
    result = subprocess.run(command, cwd=cwd, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout)
        print(result.stderr)
        raise SystemExit(result.returncode)
    return result.stdout


def main():
    examples = []
    unit_tests = []
    projects = {}
    seen = set()
    for path in sorted((ROOT / "docs").rglob("*.md")):
        text = path.read_text(encoding="utf-8")
        matches = list(MARKER.finditer(text))
        if text.count("<!-- standalone-") != len(matches):
            raise SystemExit(f"标记未紧接有效代码块：{path}")
        for match in matches:
            kind, name, language, code = match.groups()
            key = (kind, name)
            if key in seen:
                raise SystemExit(f"重复示例标识：{key}")
            seen.add(key)
            if kind == "project":
                project, relative = name.split("/", 1)
                if ".." in Path(relative).parts:
                    raise SystemExit(f"不允许项目路径越界：{name}")
                projects.setdefault(project, []).append((relative, code))
            elif kind == "test":
                unit_tests.append((name, code))
            else:
                if not language.startswith("rust") or "ignore" in language:
                    raise SystemExit(f"独立示例必须是可验证的 Rust：{name}")
                line = text[: match.start()].count("\n") + 1
                examples.append(
                    f"## {name}\n\n来源：{path.relative_to(ROOT)}:{line}\n\n"
                    f"```{language}\n{code}```\n"
                )
    if not examples:
        raise SystemExit("没有发现独立示例，拒绝报告空检查成功")
    with tempfile.TemporaryDirectory(prefix="rust-doc-examples-") as directory:
        work = Path(directory)
        suite = work / "examples.md"
        suite.write_text("\n".join(examples), encoding="utf-8")
        run(["rustdoc", "--test", "--edition", "2024", str(suite)])
        print(f"独立 Rust 示例通过：{len(examples)}（含声明的编译失败例）")
        for name, code in unit_tests:
            source = work / f"{name}.rs"
            executable = work / f"{name}-test"
            source.write_text(code, encoding="utf-8")
            run(["rustc", "--test", "--edition", "2024", "--crate-name", "doc_test",
                 str(source), "-o", str(executable)])
            output = run([str(executable)])
            if "1 passed; 0 failed" not in output:
                raise SystemExit(f"单元测试示例未执行预期的 1 个测试：{name}\n{output}")
        print(f"单元测试示例通过：{len(unit_tests)}")
        for project, files in projects.items():
            target = work / project
            for relative, code in files:
                destination = target / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_text(code, encoding="utf-8")
            output = run(["cargo", "test", "--offline", "--test", "cli",
                          "--target-dir", str(work / f"{project}-target")], cwd=target)
            if "1 passed; 0 failed" not in output:
                raise SystemExit(f"集成测试未执行预期的 1 个测试：{project}\n{output}")
        print(f"独立 Cargo 项目通过：{len(projects)}")


if __name__ == "__main__":
    main()
