"""Record successful commands and exact nextest selections within one manual run."""
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
from xml.etree import ElementTree
import zipfile


env = os.environ
tmp = Path(env["RUNNER_TEMP"])
run, sha, job = (env["GITHUB_" + k] for k in ("RUN_ID", "SHA", "JOB"))
attempt = int(env["GITHUB_RUN_ATTEMPT"])
base = "repos/" + env["GITHUB_REPOSITORY"] + "/actions/"
out = tmp / "evidence.json"


def records(path, key):
    doc = json.loads(subprocess.check_output(["gh", "api", base + path]))
    if len(doc[key]) != doc["total_count"]:
        raise SystemExit("Incomplete run history")
    return doc[key]


def eligible():
    branch = env["GITHUB_REF_NAME"]
    if (env["GITHUB_REF_TYPE"] != "branch" or not env["DEFAULT_BRANCH"]
            or branch in {"", env["DEFAULT_BRANCH"], "main", "master"} or branch.startswith("ci/")):
        raise SystemExit("Use a fresh, non-default branch outside ci/")
    # The SHA-filtered list can lag a new dispatch. Check every row on each poll.
    for poll in range(6):
        if poll:
            time.sleep(2)
        seen = False
        for item in records(f"runs?head_sha={sha}&per_page=100", "workflow_runs"):
            if item["head_sha"] != sha:
                raise SystemExit("Unexpected run history")
            if item["id"] == int(run):
                seen = True
            elif item["path"].split("@")[0] in {
                ".github/workflows/gate.yml", ".github/workflows/ci.yml", ".github/workflows/release.yml"
            }:
                raise SystemExit("This commit already has a run. Re-run failed jobs there.")
        if seen:
            break
    else:
        raise SystemExit("This run is missing from its history")
    for n in range(1, attempt):
        jobs = records(f"runs/{run}/attempts/{n}/jobs?per_page=100", "jobs")
        if not jobs or any(j["conclusion"] == "success" for j in jobs):
            raise SystemExit("Re-run failed jobs only")


def begin():
    passed, failed = set(), []
    for n in range(1, attempt):
        name = f"{job}-{n}"
        rows = records(f"runs/{run}/artifacts?name={name}&per_page=100", "artifacts")
        if not rows:
            continue
        item, = rows
        if item["name"] != name or item["expired"]:
            raise SystemExit("Previous evidence unavailable")
        data = subprocess.check_output(["gh", "api", base + f'artifacts/{int(item["id"])}/zip'])
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            if z.namelist() != ["evidence.json"] or z.getinfo("evidence.json").file_size > 16000000:
                raise SystemExit("Unexpected evidence file")
            row = json.loads(z.read("evidence.json"))
        if (row["run"], row["sha"], row["job"], row["attempt"]) != (run, sha, job, n):
            raise SystemExit("Wrong evidence identity")
        for command in row["passed"]:
            if command in passed:
                raise SystemExit("Duplicate pass")
            passed.add(command)
        if n == attempt - 1:
            failed = row.get("tests", {}).get("failed", [])
    (tmp / "prior.json").write_text(json.dumps(dict(passed=sorted(passed), failed=failed)))
    out.write_text(json.dumps(dict(run=run, sha=sha, job=job, attempt=attempt, passed=[])))


def select(failed):
    suites = json.loads((tmp / "list.json").read_text())["rust-suites"]
    full, other = set(), set()
    for binary, suite in suites.items():
        for name, case in suite["testcases"].items():
            match = case["filter-match"]
            if match["status"] == "matches":
                full.add((binary, name))
            elif match["reason"] == "partition":
                other.add((binary, name))
    wanted = [tuple(pair) for pair in failed]
    if not full or len(wanted) != len(set(wanted)) or not set(wanted) <= full:
        raise SystemExit("Invalid partition or retry selection")
    if not wanted and attempt > 1:
        print("No failed test list from preceding attempt. Running the entire part.")
    with (tmp / "filters").open("w") as f:
        for binary, name in wanted:
            if not all(re.fullmatch(r"[A-Za-z0-9_.:/-]+", v) for v in (binary, name)):
                raise SystemExit("Cannot express exact test filter")
            print(f"binary_id(={binary}) & test(={name})", file=f)
            print("Retry", binary, name)
    print("Selected", len(wanted or full), "of", len(full))
    (tmp / "suite.json").write_text(json.dumps(dict(full=sorted(full), other=sorted(other))))


def finish(row, prior, status):
    tests = json.loads((tmp / "suite.json").read_text())
    selected = prior["failed"] or tests["full"]
    root = ElementTree.parse("target/nextest/default/results.xml")
    ran, failed = [], []
    for test in root.iter("testcase"):
        pair = [test.attrib["classname"], test.attrib["name"]]
        if test.find("skipped") is None:
            ran.append(pair)
        if test.find("failure") is not None or test.find("error") is not None:
            failed.append(pair)
    if sorted(ran) != sorted(selected):
        raise SystemExit("Test names or count disagree with the selection")
    row["tests"] = dict(tests, ran=sorted(ran), failed=sorted(failed))
    if failed or status:
        out.write_text(json.dumps(row))
        raise SystemExit("Test command failed")


def main(mode):
    if mode == "eligible":
        return eligible()
    if mode == "begin":
        return begin()
    prior = json.loads((tmp / "prior.json").read_text())
    row = json.loads(out.read_text())
    if mode == "skip":
        print("yes" if sys.argv[2] in prior["passed"] else "no")
        return
    if mode == "select":
        return select(prior["failed"])
    if mode == "finish":
        finish(row, prior, int(sys.argv[2]))
        command = job
    elif mode == "pass":
        command = sys.argv[2]
    else:
        raise SystemExit("Unknown action")
    if command in row["passed"] or command in prior["passed"]:
        raise SystemExit("Repeated successful command")
    row["passed"].append(command)
    out.write_text(json.dumps(row))


if __name__ == "__main__":
    main(sys.argv[1])
