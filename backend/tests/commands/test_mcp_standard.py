import asyncio
import os
import stat
import subprocess
import sys
import time

import pytest

from conftest import BACKEND, ORIGIN, window_headers

REFUSED = {"detail": "Only the formfabric window can do this"}
NO_ENGINE = "the native engine is not built on this machine; CI's backend job builds it and runs these"
FILE_TOOLS = {"file_save", "file_open", "exchange_export_dxf", "exchange_import_dxf", "fabric_export", "fabric_import", "export_run", "gameready_run",
              "schematic_export", "capture_write", "bake_run", "component_save", "body_import", "trim_import", "motion_import", "link_start", "library_set_roots", "library_add"}


def engine_absent() -> bool:
    from app.services import engine

    return not engine.available()


def needs_engine():
    if engine_absent():
        pytest.skip(NO_ENGINE)


@pytest.fixture
def fresh(client):
    from app.core import prefs
    from app.services import agents

    agents.reset()
    agents.seen()
    yield
    agents.reset()
    agents._last_poll = 0.0
    prefs.update({"agentsAllowed": True, "agentFolders": []})


def tool(name: str) -> dict:
    from app.services import mcp_tools

    return next(t for t in mcp_tools.tools() if t["name"] == name)


def agent_call(name: str, args: dict, choice: str | None = None, choices: list[str] | None = None) -> tuple[dict, list[dict]]:
    """Run one outside-agent call; answer each question the window would show with the next choice."""
    from app.services import agents, mcp_tools

    answers = list(choices or ([choice] if choice else []))
    asked: list[dict] = []

    async def ask(t: str, question: str, outside: bool):
        return await agents.permit(t, False, question, outside, "probe")

    async def run():
        task = asyncio.ensure_future(mcp_tools.call(name, args, tool(name), ask, "probe"))
        while not task.done():
            agents.seen()
            waiting = agents.pending()
            if waiting and answers:
                asked.append(waiting)
                agents.answer(waiting["id"], answers.pop(0))
            await asyncio.sleep(0.01)
        return task.result()

    return asyncio.run(run()), asked


def text_of(result: dict) -> str:
    return result["content"][0]["text"]


def test_the_engine_will_not_hand_its_window_key_to_a_caller_without_the_launch_code(bare, monkeypatch):
    from app.core import window_guard

    monkeypatch.setenv(window_guard.CLAIM_PRINT_ENV, "1")
    monkeypatch.setitem(window_guard.CLAIM, "claimed", False)
    monkeypatch.setitem(window_guard.CLAIM, "secondClaim", False)
    assert bare.post("/api/window/key").status_code == 403
    assert bare.post("/api/window/key", json={"code": "guess-" + "x" * 20}).status_code == 403
    assert window_guard.CLAIM["claimed"] is False


def test_the_launch_code_claims_the_key_once_and_a_second_claim_is_told_no(bare, monkeypatch):
    from app.core import config, window_guard

    monkeypatch.setenv(window_guard.CLAIM_PRINT_ENV, "1")
    monkeypatch.setitem(window_guard.CLAIM, "claimed", False)
    monkeypatch.setitem(window_guard.CLAIM, "secondClaim", False)
    first = bare.post("/api/window/key", json={"code": window_guard.CLAIM_CODE})
    assert first.status_code == 200 and first.json() == {"key": config.window_token()}
    again = bare.post("/api/window/key", json={"code": window_guard.CLAIM_CODE})
    assert again.status_code == 409 and "key" not in again.json()


def test_an_engine_started_with_no_terminal_and_no_code_offers_no_claim_at_all(bare, monkeypatch):
    from app.core import window_guard

    monkeypatch.delenv(window_guard.CLAIM_PRINT_ENV, raising=False)
    monkeypatch.setitem(window_guard.CLAIM, "claimed", False)
    r = bare.post("/api/window/key", json={"code": window_guard.CLAIM_CODE})
    assert r.status_code == 404 and "key" not in r.json()


def test_the_launch_code_is_gone_from_the_engine_environment_once_it_starts():
    code = "import os\nfrom app.core import window_guard\nprint(os.environ.get('FFB_WINDOW_CLAIM_CODE'), window_guard.CLAIM_CODE)"
    env = {**os.environ, "FFB_WINDOW_CLAIM_CODE": "launcher-made-code-123"}
    done = subprocess.run([sys.executable, "-c", code], cwd=BACKEND, capture_output=True, text=True, timeout=60, env=env)
    assert done.stdout.split() == ["None", "launcher-made-code-123"]


def test_the_claim_address_is_printed_to_a_terminal_and_names_the_code(monkeypatch, capsys):
    from app.core import window_guard

    monkeypatch.setenv(window_guard.CLAIM_PRINT_ENV, "1")
    monkeypatch.setitem(window_guard.CLAIM, "claimed", False)
    assert window_guard.announce_claim("http://127.0.0.1:8291") is True
    assert capsys.readouterr().err == f"formfabric window: open http://127.0.0.1:8291/#claim={window_guard.CLAIM_CODE}\n"


def test_every_api_read_but_a_short_named_list_refuses_a_caller_without_a_key(app, bare):
    from app.core import window_guard

    answered = []
    for path, item in app.openapi()["paths"].items():
        if "get" not in item or path in window_guard.OPEN_READS or path in window_guard.OPEN:
            continue
        concrete = path.replace("{", "").replace("}", "")
        r = bare.get(concrete)
        if r.status_code != (401 if path in window_guard.AGENT_READS else 403):
            answered.append(f"{path} {r.status_code}")
    assert not answered, "reads that answer a caller with no key: " + ", ".join(answered)
    assert set(window_guard.OPEN_READS) == {"/api/health", "/api/version", "/api/engine/catalogue"}
    assert set(window_guard.OPEN) == {"/api/window/key", "/api/mcp/permit"}
    assert bare.get("/api/window/key").json() == {"secondClaim": window_guard.CLAIM["secondClaim"]}


def raw_get(app, path: str) -> int:
    sent: list[dict] = []

    async def receive():
        return {"type": "http.request", "body": b"", "more_body": False}

    async def send(message):
        sent.append(message)

    headers = [(b"host", ORIGIN.split("//")[1].encode()), *((k.encode(), v.encode()) for k, v in window_headers().items())]
    scope = {"type": "http", "asgi": {"version": "3.0"}, "http_version": "1.1", "method": "GET", "scheme": "http", "path": path, "raw_path": path.encode(),
             "query_string": b"", "root_path": "", "headers": headers, "client": ("127.0.0.1", 50000), "server": ("127.0.0.1", 8291)}
    asyncio.run(app(scope, receive, send))
    return next(m["status"] for m in sent if m["type"] == "http.response.start")


@pytest.mark.parametrize("path", ["/api//recent", "/api/./recent", "/api/x/../recent", "/api/recent/", "//api/recent", "/api/recent/.."])
def test_a_spelling_of_a_private_path_that_is_not_its_plain_form_is_refused(app, client, path):
    assert raw_get(app, "/api/recent") == 200
    assert raw_get(app, path) in (403, 404)


def test_a_window_write_without_its_own_origin_is_refused(bare):
    r = bare.post("/api/mcp/reset", headers=window_headers())
    assert r.status_code == 403 and r.json() == REFUSED
    r = bare.post("/api/mcp/reset", headers={**window_headers(), "origin": "http://127.0.0.1:7777"})
    assert r.status_code == 403


def test_the_agent_key_opens_the_mcp_endpoint_and_its_status_and_nothing_else(agent):
    r = agent.post("/api/mcp", json={"jsonrpc": "2.0", "id": 1, "method": "ping"})
    assert r.status_code == 200 and r.json()["result"] == {}
    status = agent.get("/api/mcp/status")
    assert status.status_code == 200 and status.json()["asking"] is False and "seal" not in status.json()
    for method, path in (("GET", "/api/recent"), ("POST", "/api/mcp/consent"), ("POST", "/api/mcp/status"), ("POST", "/api/commands/agents.prefs")):
        r = agent.request(method, path, json={})
        assert r.status_code == 403, f"{method} {path}"


def test_the_agent_key_file_is_private_to_this_user(client):
    from app.core import agent_key, config

    held = agent_key.path_in(config.data_dir())
    assert held.exists() and agent_key.valid(agent_key.read(config.data_dir()))
    if os.name != "nt":
        assert stat.S_IMODE(held.stat().st_mode) == 0o600


def test_without_any_key_the_mcp_endpoint_says_where_the_agent_key_lives(bare):
    r = bare.post("/api/mcp", json={"jsonrpc": "2.0", "id": 1, "method": "ping"})
    assert r.status_code == 401 and "mcp-agent.key" in r.json()["detail"]
    assert "Bearer" in r.headers["www-authenticate"]
    assert r.json()["endpoint"].endswith("/api/mcp") and r.json()["keyFile"].endswith("mcp-agent.key")


def test_a_picture_in_chat_loads_only_with_a_fresh_ticket_for_that_picture(bare, client):
    from app.core import window_guard

    path = "/api/chat/image/shot.png"
    assert bare.get(path).status_code == 403
    ticket = client.post("/api/window/ticket", json={"path": path}).json()["ticket"]
    assert bare.get(f"{path}?ticket={ticket}").status_code != 403
    assert bare.get(f"/api/chat/image/other.png?ticket={ticket}").status_code == 403
    stale = window_guard.ticket(path, now=time.time() - 120)
    assert bare.get(f"{path}?ticket={stale}").status_code == 403
    assert bare.post("/api/window/ticket", json={"path": path}).status_code == 403
    assert client.post("/api/window/ticket", json={"path": "/api/recent"}).status_code == 400


def test_a_ticket_is_bound_to_its_query_and_a_strange_ticket_is_refused_not_a_crash(bare, client):
    path = "/api/chat/image/shot.png"
    ticket = client.post("/api/window/ticket", json={"path": f"{path}?size=small"}).json()["ticket"]
    assert bare.get(f"{path}?size=small&ticket={ticket}").status_code != 403
    assert bare.get(f"{path}?ticket={ticket}&size=small").status_code != 403
    assert bare.get(f"{path}?size=large&ticket={ticket}").status_code == 403
    assert bare.get(f"{path}?ticket={ticket}").status_code == 403
    for strange in ("%C3%A9%C3%A9", "9999999999.%E2%9C%93", "1.2.3", "%00"):
        assert bare.get(f"{path}?ticket={strange}").status_code == 403


def test_tickets_never_reach_the_access_log():
    import logging

    from app.core import quiet_log

    quiet_log.install()
    record = logging.LogRecord("uvicorn.access", logging.INFO, "", 0, '%s - "%s %s HTTP/%s" %d', ("127.0.0.1:1", "GET", "/api/chat/image/a.png?ticket=123.abcdef", "1.1", 403), None)
    for f in logging.getLogger("uvicorn.access").filters:
        f.filter(record)
    assert "abcdef" not in record.getMessage() and "ticket=hidden" in record.getMessage()


def test_every_tool_has_a_title_four_hints_and_refuses_extra_arguments(client):
    from app.services import mcp_tools

    listed = mcp_tools.tools()
    assert len(listed) > 6
    for t in listed:
        hints = t["annotations"]
        assert hints["title"] and hints["title"] != t["name"], t["name"]
        assert all(isinstance(hints[h], bool) for h in mcp_tools.HINTS), t["name"]
        assert not (hints["readOnlyHint"] and hints["destructiveHint"]), t["name"]
        assert t["inputSchema"]["additionalProperties"] is False, t["name"]


def test_no_file_tool_says_it_reaches_the_open_world_and_writers_say_they_are_destructive(client):
    needs_engine()
    from app.services import mcp_tools

    listed = {t["name"]: t["annotations"] for t in mcp_tools.tools()}
    for name in FILE_TOOLS & set(listed):
        assert listed[name]["openWorldHint"] is False, name
    for name in ("file_save", "export_run", "bake_run", "schematic_export", "capture_write", "exchange_export_dxf", "fabric_export"):
        assert listed[name]["destructiveHint"] is True, name


def test_the_tool_list_answers_with_the_engine_tools_before_the_engine_is_built(monkeypatch, client):
    from app.services import engine, mcp_tools

    monkeypatch.setattr(engine, "_engine", None)
    names = {t["name"] for t in mcp_tools.tools()}
    assert {"pattern_get", "file_save", "assist_size"} <= names


def test_an_unknown_or_wrong_typed_argument_comes_back_as_a_tool_error_naming_what_it_takes(fresh):
    needs_engine()
    result, asked = agent_call("pattern_get", {"pannel": 1})
    assert result["isError"] is True and "does not take pannel" in text_of(result) and "panel (integer)" in text_of(result)
    result, _ = agent_call("pattern_get", {"panel": "one"})
    assert result["isError"] is True and "panel must be integer" in text_of(result)
    assert asked == []


def test_agents_switched_off_refuse_read_only_and_changing_tools(fresh):
    needs_engine()
    from app.core import prefs

    prefs.update({"agentsAllowed": False})
    for name, args in (("pattern_get", {}), ("pattern_rectangle", {"width": 10.0, "height": 10.0})):
        result, asked = agent_call(name, args, choice="once")
        assert result["isError"] is True and "switched off" in text_of(result), name
        assert asked == []


def test_by_default_read_only_tools_answer_without_asking(fresh):
    needs_engine()
    result, asked = agent_call("pattern_get", {})
    assert not result.get("isError") and "panels" in result["structuredContent"]
    assert asked == []


def test_a_changing_tool_is_refused_when_no_window_is_open(fresh):
    needs_engine()
    from app.services import agents

    agents._last_poll = 0.0
    before = len(agent_call("pattern_get", {})[0]["structuredContent"]["panels"])
    result, _ = agent_call_without_window("pattern_rectangle", {"width": 10.0, "height": 10.0})
    assert result["isError"] is True and "window is not open" in text_of(result)
    assert len(agent_call("pattern_get", {})[0]["structuredContent"]["panels"]) == before


def agent_call_without_window(name: str, args: dict) -> tuple[dict, list]:
    from app.services import agents, mcp_tools

    async def ask(t, q, o):
        return await agents.permit(t, False, q, o, "probe")

    agents._last_poll = 0.0
    return asyncio.run(mcp_tools.call(name, args, tool(name), ask, "probe")), []


def test_once_allows_one_call_and_the_next_call_asks_again(fresh):
    needs_engine()
    rect = {"width": 11.0, "height": 12.0}
    first, asked = agent_call("pattern_rectangle", rect, choice="once")
    second, asked_again = agent_call("pattern_rectangle", rect, choice="deny")
    assert not first.get("isError") and len(asked) == 1
    assert second["isError"] is True and len(asked_again) == 1 and "declined" in text_of(second)
    agent_call("history_undo", {}, choice="once")


def test_always_for_a_tool_stops_asking_for_that_tool_only(fresh):
    needs_engine()
    rect = {"width": 13.0, "height": 14.0}
    _, asked = agent_call("pattern_rectangle", rect, choice="always")
    assert asked[0]["always"] is True
    second, asked_again = agent_call("pattern_rectangle", rect)
    assert not second.get("isError") and asked_again == []
    other, asked_other = agent_call("history_undo", {}, choice="once")
    assert len(asked_other) == 1
    agent_call("history_undo", {}, choice="once")


def test_a_tool_that_stores_settings_or_folders_is_never_offered_always_and_a_stray_grant_is_not_honoured(fresh):
    from app.services import agents

    catalogue = {t["name"] for t in tool_names()}
    for name in agents.NO_ALWAYS:
        assert name in catalogue, name
        assert agents.always_offered(name) is False
    agents.ALWAYS_TOOLS.add("sim_settings")

    async def probe():
        task = asyncio.ensure_future(agents.permit("sim_settings", False, "x", False, "probe"))
        await asyncio.sleep(0.05)
        waiting = agents.pending()
        agents.answer(waiting["id"], "deny")
        return waiting, await task

    agents.seen()
    waiting, refused = asyncio.run(probe())
    assert waiting["tool"] == "sim_settings" and waiting["always"] is False and refused


def tool_names():
    from app.services import mcp_tools

    return mcp_tools.tools()


def test_always_is_answered_as_once_when_it_was_not_offered(fresh):
    from app.services import agents

    async def probe():
        task = asyncio.ensure_future(agents.permit("library_set_roots", False, "x", False, "probe"))
        await asyncio.sleep(0.05)
        agents.answer(agents.pending()["id"], "always")
        return await task

    agents.seen()
    assert asyncio.run(probe()) is None
    assert "library_set_roots" not in agents.ALWAYS_TOOLS


def test_a_fifth_waiting_question_is_refused_at_once(fresh):
    from app.services import agents

    async def probe():
        tasks = [asyncio.ensure_future(agents.permit(f"tool_{i}", False, "x", False, "probe")) for i in range(4)]
        await asyncio.sleep(0.05)
        fifth = await agents.permit("tool_5", False, "x", False, "probe")
        for waiting in list(agents._queue):
            agents.answer(waiting["id"], "deny")
        await asyncio.gather(*tasks)
        return fifth

    agents.seen()
    assert "Four questions are already waiting" in asyncio.run(probe())


def test_the_question_shows_every_argument_with_hidden_characters_escaped(fresh):
    needs_engine()
    _, asked = agent_call("pattern_rectangle", {"width": 15.0, "height": 16.0, "name": "Front‮evil​" + "z" * 900}, choice="deny")
    question = asked[0]["question"]
    assert "width=15.0" in question and "height=16.0" in question
    assert "name=Front\\u202eevil\\u200b" + "z" * 900 in question
    assert "‮" not in question and "​" not in question


def test_the_shown_agent_name_is_normalised_escaped_and_cut_to_sixty_characters():
    from app.services import agents

    assert agents.label("Ｃｌａｕｄｅ‮") == "Outside agent: Claude\\u202e"
    assert len(agents.shown_name("x" * 200)) == 60


@pytest.mark.parametrize("given", ["relative/out.ffbrc", " /tmp/out.ffbrc", "/tmp/out.ffbrc ", "", "/tmp/../tmp/out.ffbrc", "/tmp//out.ffbrc", "/tmp/./out.ffbrc"])
def test_a_path_that_is_not_given_exactly_as_a_plain_absolute_path_is_refused_before_asking(fresh, given):
    needs_engine()
    result, asked = agent_call("file_save", {"path": given}, choice="once")
    assert result["isError"] is True and asked == []


def agent_folder():
    from app.services import agent_paths

    return agent_paths.agent_dir()


def test_a_save_into_the_agent_folder_is_asked_shows_the_file_and_creates_it(fresh):
    needs_engine()
    target = agent_folder() / f"made-{time.time_ns()}.ffbrc"
    result, asked = agent_call("file_save", {"path": str(target)}, choice="once")
    assert not result.get("isError"), result
    assert target.is_file() and target.stat().st_size > 0
    assert str(target) in asked[0]["question"] and "Outside" not in asked[0]["question"]
    assert not list(agent_folder().glob(".*.tmp"))


def test_a_save_onto_an_existing_file_is_refused_and_the_file_is_untouched(fresh):
    needs_engine()
    target = agent_folder() / f"kept-{time.time_ns()}.ffbrc"
    target.write_bytes(b"the person's work")
    result, asked = agent_call("file_save", {"path": str(target)}, choice="once")
    assert result["isError"] is True and "never replaces" in text_of(result)
    assert target.read_bytes() == b"the person's work" and asked == []


def test_a_denied_export_never_reaches_the_engine_and_writes_nothing(fresh, tmp_path, monkeypatch):
    needs_engine()
    from app.services import engine

    before = agent_call("pattern_get", {})[0]["structuredContent"]
    ran: list[str] = []
    real = engine.dispatch
    monkeypatch.setattr(engine, "dispatch", lambda name, args, notify=True, shown=None: ran.append(name) or real(name, args, notify, shown))
    target = tmp_path / "denied.svg"
    result, asked = agent_call("schematic_export", {"path": str(target)}, choice="deny")
    assert result["isError"] is True and len(asked) == 1 and ran == []
    monkeypatch.setattr(engine, "dispatch", real)
    assert not target.exists() and list(tmp_path.iterdir()) == []
    assert agent_call("pattern_get", {})[0]["structuredContent"] == before


def test_a_write_outside_the_agent_folders_names_the_place_and_is_never_offered_always(fresh, tmp_path):
    needs_engine()
    agent_call("pattern_rectangle", {"width": 100.0, "height": 80.0}, choice="once")
    target = tmp_path / "drawing.svg"
    result, asked = agent_call("schematic_export", {"path": str(target)}, choice="once")
    agent_call("history_undo", {}, choice="once")
    assert not result.get("isError"), result
    assert target.is_file()
    assert "Outside the agent folders" in asked[0]["question"] and str(target.resolve()) in asked[0]["question"]
    assert asked[0]["always"] is False


def test_a_folder_the_person_granted_is_not_called_outside(fresh, tmp_path):
    needs_engine()
    from app.core import prefs

    prefs.update({"agentFolders": [str(tmp_path.resolve())]})
    agent_call("pattern_rectangle", {"width": 100.0, "height": 80.0}, choice="once")
    target = tmp_path.resolve() / "granted.svg"
    result, asked = agent_call("schematic_export", {"path": str(target)}, choice="once")
    agent_call("history_undo", {}, choice="once")
    assert not result.get("isError"), result
    assert target.is_file() and "Outside" not in asked[0]["question"] and asked[0]["always"] is True


def test_an_always_grant_does_not_cover_a_later_call_outside_the_agent_folders(fresh, tmp_path):
    needs_engine()
    agent_call("pattern_rectangle", {"width": 100.0, "height": 80.0}, choice="once")
    inside = agent_folder() / f"inside-{time.time_ns()}.svg"
    _, first = agent_call("schematic_export", {"path": str(inside)}, choice="always")
    outside = tmp_path / "outside.svg"
    result, later = agent_call("schematic_export", {"path": str(outside)}, choice="deny")
    agent_call("history_undo", {}, choice="once")
    assert first[0]["always"] is True and inside.is_file()
    assert len(later) == 1 and result["isError"] is True and not outside.exists()


def test_a_link_is_not_followed_for_an_agent_read(fresh, tmp_path):
    needs_engine()
    real = agent_folder() / f"real-{time.time_ns()}.ffbrc"
    agent_call("file_save", {"path": str(real)}, choice="once")
    link = agent_folder() / f"link-{time.time_ns()}.ffbrc"
    link.symlink_to(real)
    result, asked = agent_call("file_open", {"path": str(link)}, choice="once")
    assert result["isError"] is True and "link" in text_of(result) and asked == []


def test_a_hard_linked_file_is_not_read_for_an_agent(fresh):
    needs_engine()
    real = agent_folder() / f"twin-{time.time_ns()}.ffbrc"
    agent_call("file_save", {"path": str(real)}, choice="once")
    twin = agent_folder() / f"twin2-{time.time_ns()}.ffbrc"
    os.link(real, twin)
    result, asked = agent_call("file_open", {"path": str(twin)}, choice="once")
    assert result["isError"] is True and "hard link" in text_of(result) and asked == []


def test_formfabrics_own_data_folder_is_closed_to_agent_reads(fresh, client):
    needs_engine()
    from app.core import agent_key, config

    result, asked = agent_call("file_open", {"path": str(agent_key.path_in(config.data_dir()))}, choice="once")
    assert result["isError"] is True and "data folder" in text_of(result) and asked == []


def test_tools_that_keep_writing_or_store_folders_are_for_the_window_only(fresh, tmp_path):
    needs_engine()
    for name, args in (("link_start", {"folder": str(tmp_path)}), ("library_set_roots", {"paths": [str(tmp_path)], "confirmed": True}),
                       ("library_set_roots", {"paths": [], "confirmed": True}), ("component_save", {"id": 1, "path": str(tmp_path / "c.ffcomp")})):
        result, asked = agent_call(name, args, choice="once")
        assert result["isError"] is True and "window" in text_of(result), name
        assert asked == [], name


def test_a_granted_folder_must_be_listed_as_exact_absolute_paths(client, fresh, tmp_path):
    from app.core import prefs

    assert prefs.update({"agentFolders": [str(tmp_path)]})["agentFolders"] == [str(tmp_path)]
    with pytest.raises(ValueError):
        prefs.update({"agentFolders": ["relative"]})
    with pytest.raises(ValueError):
        prefs.update({"agentFolders": ["/tmp/../etc"]})
    assert client.post("/api/commands/agents.prefs", json={"agentFolders": ["/tmp/x/"]}).status_code >= 400
