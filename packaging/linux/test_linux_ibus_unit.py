#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
# Copyright (c) 2026 Nguyen Phuc Son Tung <npst66@gmail.com>
"""Bộ kiểm thử đơn vị toàn diện (0 phụ thuộc ngoài) cho 3 mô-đun Python Linux:
`ibus-engine-ev`, `ev_updater.py`, và `ev_settings_data.py`.

Chạy được trên cả macOS lẫn Linux không cần GTK/IBus thật nhờ lớp giả lập `gi.repository`."""

from __future__ import annotations

import base64
import contextlib
import hashlib
import io
import json
import os
import pathlib
import select
import shutil
import subprocess
import sys
import tarfile
import tempfile
import types
import unittest
from unittest import mock

LINUX_DIR = pathlib.Path(__file__).resolve().parent
if str(LINUX_DIR) not in sys.path:
    sys.path.insert(0, str(LINUX_DIR))

import ev_settings_data as cfg  # noqa: E402
import ev_updater as upd  # noqa: E402


def _load_ibus_module() -> dict:
    """Nạp tệp `ibus-engine-ev` (không có đuôi .py) vào namespace độc lập để kiểm thử."""
    ibus_path = LINUX_DIR / "ibus-engine-ev"
    ns: dict = {"__name__": "__envi_ibus_test__", "__file__": str(ibus_path)}
    exec(compile(ibus_path.read_text(encoding="utf-8"), str(ibus_path), "exec"), ns)
    return ns


def _make_fake_gi():
    """Tạo cặp mô-đun giả lập `gi` và `gi.repository` (IBus, GLib, GObject, Atspi)."""
    gi_mod = types.ModuleType("gi")
    gi_mod.require_version = lambda _name, _ver: None  # type: ignore[attr-defined]

    repo_mod = types.ModuleType("gi.repository")
    idle_callbacks: list = []

    class FakeGLib:
        @staticmethod
        def idle_add(fn, *args):
            idle_callbacks.append((fn, args))
            return len(idle_callbacks)

        class MainLoop:
            def run(self): pass
            def quit(self): pass

    class FakeGObject:
        @staticmethod
        def type_from_name(name): return name

    class FakeText:
        def __init__(self, s: str): self._s = s
        def get_text(self) -> str: return self._s
        @classmethod
        def new_from_string(cls, s: str) -> "FakeText": return cls(s)

    class FakeEngine:
        def __init__(self) -> None:
            self.client_capabilities = 0
            self.committed: list[str] = []
            self.preedits: list[tuple[str, int, bool]] = []
            self.hidden_count = 0
            self.deleted_surrounding: list[tuple[int, int]] = []
            self._surrounding = ("", 0, 0)
            self.destroyed = False

        def commit_text(self, text_obj) -> None: self.committed.append(text_obj.get_text())
        def update_preedit_text(self, text_obj, cursor_pos: int, visible: bool) -> None:
            self.preedits.append((text_obj.get_text(), cursor_pos, visible))
        def hide_preedit_text(self) -> None: self.hidden_count += 1
        def get_surrounding_text(self):
            txt, cur, anc = self._surrounding
            return FakeText(txt), cur, anc
        def delete_surrounding_text(self, offset: int, nchars: int) -> None:
            self.deleted_surrounding.append((offset, nchars))
        def forward_key_event(self, keyval: int, keycode: int, state: int) -> None:
            self.forwarded_keys = getattr(self, "forwarded_keys", [])
            self.forwarded_keys.append((keyval, keycode, state))
        def do_destroy(self) -> None: self.destroyed = True
        def do_set_surrounding_text(self, text_obj, cursor_pos: int, anchor_pos: int) -> None:
            self._surrounding = (text_obj.get_text(), cursor_pos, anchor_pos)

    class FakeModifierType:
        RELEASE_MASK, CONTROL_MASK, SHIFT_MASK, MOD1_MASK, SUPER_MASK = (1 << 30, 1 << 2, 1 << 0, 1 << 3, 1 << 26)

    class FakeInputPurpose:
        FREE_FORM, PASSWORD, PIN = 0, 5, 6

    class FakeCapabilite:
        SURROUNDING_TEXT = 1 << 5

    class _NoopObj:
        @classmethod
        def new(cls, *_a): return cls()
        def get_connection(self): return object()
        def connect(self, *_a): pass
        def request_name(self, *_a): pass
        def register_component(self, *_a): pass
        def add_engine(self, *_a): pass

    class FakeIBus:
        Engine, Text, ModifierType, InputPurpose, Capabilite = FakeEngine, FakeText, FakeModifierType, FakeInputPurpose, FakeCapabilite
        Bus = Factory = Component = EngineDesc = _NoopObj
        KEY_Control_L, KEY_Control_R, KEY_Shift_L, KEY_Shift_R = 0xFFE3, 0xFFE4, 0xFFE1, 0xFFE2
        KEY_Alt_L, KEY_Alt_R = 0xFFE9, 0xFFEA
        KEY_BackSpace, KEY_space, KEY_Return, KEY_KP_Enter, KEY_Escape, KEY_Tab, KEY_Left = 0xFF08, 0x0020, 0xFF0D, 0xFF8D, 0xFF1B, 0xFF09, 0xFF51
        KEY_KP_0, KEY_KP_9 = 0xFFB0, 0xFFB9
        @staticmethod
        def init(): pass
        @staticmethod
        def keyval_to_unicode(keyval: int) -> str:
            return chr(keyval) if 0x20 <= keyval <= 0x10FFFF else ""

    class FakeAtspi:
        class StateType:
            ACTIVE = 1
        class Role:
            DOCUMENT_WEB, FRAME = 90, 22
        _desktop = None
        _timeouts: list[tuple[int, int]] = []
        @classmethod
        def set_timeout(cls, a: int, b: int) -> None: cls._timeouts.append((a, b))
        @classmethod
        def get_desktop(cls, _idx: int): return cls._desktop

    repo_mod.GLib = FakeGLib  # type: ignore[attr-defined]
    repo_mod.GObject = FakeGObject  # type: ignore[attr-defined]
    repo_mod.IBus = FakeIBus  # type: ignore[attr-defined]
    repo_mod.Atspi = FakeAtspi  # type: ignore[attr-defined]
    gi_mod.repository = repo_mod  # type: ignore[attr-defined]
    return gi_mod, repo_mod, FakeIBus, FakeAtspi, idle_callbacks


class _FakeDaemonProc:
    """Tiến trình daemon giả lập đọc lệnh qua stdin và trả lời theo danh sách cài sẵn."""

    def __init__(self, responses: list[str] | None = None, hang_on: str | None = None, kill_needed: bool = False):
        self.commands: list[str] = []
        self._responses = list(responses or [])
        self._hang_on = hang_on
        self._kill_needed = kill_needed
        self._alive = True
        self.terminated = False
        self.killed = False
        self.stdin = self
        self.stdout = self
        self._last_cmd = ""

    def write(self, data: str) -> int:
        self._last_cmd = data.strip()
        self.commands.append(self._last_cmd)
        return len(data)

    def flush(self) -> None:
        pass

    def readline(self) -> str:
        if self._responses:
            return self._responses.pop(0) + "\n"
        return "OK\n"

    def poll(self):
        return None if self._alive else 0

    def terminate(self) -> None:
        self.terminated = True
        if not self._kill_needed:
            self._alive = False

    def kill(self) -> None:
        self.killed = True
        self._alive = False

    def wait(self, timeout=None) -> int:
        if self._kill_needed and not self.killed:
            raise subprocess.TimeoutExpired("ev-ime-daemon", timeout or 0.2)
        self._alive = False
        return 0

    def close(self) -> None:
        pass


class TestIBusEngine(unittest.TestCase):
    """Kiểm thử toàn bộ logic cầu nối IBus (`ibus-engine-ev`) bằng giả lập `gi.repository`."""

    def setUp(self) -> None:
        self.ns = _load_ibus_module()

    def test_resolve_hotkey_and_detect_remote_all_compositors(self) -> None:
        ns = self.ns
        with mock.patch("shutil.which", return_value="/usr/bin/ev-ime-daemon"):
            self.assertEqual(ns["resolve_daemon_bin"](), "/usr/bin/ev-ime-daemon")
        with mock.patch("shutil.which", return_value=None), \
             mock.patch("os.path.isfile", return_value=False):
            self.assertEqual(ns["resolve_daemon_bin"](), "ev-ime-daemon")

        # Đọc toggleHotkey từ config.json.
        with tempfile.TemporaryDirectory() as td:
            cfg_file = pathlib.Path(td) / "config.json"
            cfg_file.write_text(json.dumps({"toggleHotkey": "Alt+Z"}), encoding="utf-8")
            with mock.patch("os.path.expanduser", return_value=str(cfg_file)):
                self.assertEqual(ns["load_toggle_hotkey"](), "alt+z")
            cfg_file.unlink()
            with mock.patch("os.path.expanduser", return_value=str(cfg_file)):
                self.assertEqual(ns["load_toggle_hotkey"](), "ctrl+shift")

        # Kiểm tra dò cửa sổ trên Hyprland, Sway, KDE Wayland (kdotool ưu tiên trước xprop), X11 và lỗi timeout.
        ns["_REMOTE_CACHE_TS"] = 0.0
        with mock.patch.dict(os.environ, {"HYPRLAND_INSTANCE_SIGNATURE": "1"}, clear=True), \
             mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c == "hyprctl" else None), \
             mock.patch("subprocess.run", return_value=mock.Mock(returncode=0, stdout="Window 1:\n\tclass: kitty\n")):
            self.assertEqual(ns["detect_linux_remote_session"](), ("kitty", False))
            # Lần gọi kế tiếp trong 50 ms phải trả về từ cache.
            self.assertEqual(ns["detect_linux_remote_session"](), ("kitty", False))

        ns["_REMOTE_CACHE_TS"] = 0.0
        sway_json = json.dumps({"nodes": [{"focused": True, "app_id": "remmina", "name": "Remmina"}]})
        with mock.patch.dict(os.environ, {"SWAYSOCK": "/tmp/s"}, clear=True), \
             mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c == "swaymsg" else None), \
             mock.patch("subprocess.run", return_value=mock.Mock(returncode=0, stdout=sway_json)):
            self.assertEqual(ns["detect_linux_remote_session"](), ("linux-remote", True))

        ns["_REMOTE_CACHE_TS"] = 0.0
        with mock.patch.dict(os.environ, {"WAYLAND_DISPLAY": "wayland-0", "DISPLAY": ":0"}, clear=True), \
             mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c in ("kdotool", "xprop") else None), \
             mock.patch("subprocess.run", side_effect=[
                 mock.Mock(returncode=0, stdout="org.kde.konsole\n"),
                 mock.Mock(returncode=0, stdout="Konsole\n"),
             ]):
            self.assertEqual(ns["detect_linux_remote_session"](), ("org.kde.konsole", False))

        ns["_REMOTE_CACHE_TS"] = 0.0
        with mock.patch.dict(os.environ, {"DISPLAY": ":0"}, clear=True), \
             mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c == "xprop" else None), \
             mock.patch("subprocess.run", side_effect=[
                 mock.Mock(returncode=0, stdout="_NET_ACTIVE_WINDOW(WINDOW): window id # 0x2a\n"),
                 mock.Mock(returncode=0, stdout='WM_CLASS(STRING) = "code", "Code"\n'),
             ]):
            self.assertEqual(ns["detect_linux_remote_session"](), ("Code", False))

        ns["_REMOTE_CACHE_TS"] = 0.0
        with mock.patch.dict(os.environ, {"DISPLAY": ":0"}, clear=True), \
             mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c == "xprop" else None), \
             mock.patch("subprocess.run", side_effect=subprocess.TimeoutExpired("xprop", 0.05)):
            # Rà soát 02/01/2027: hỏi không kịp thì không còn giữ tên ứng dụng trước ("Code") nữa mà dùng
            # tên trung tính; cờ "từ xa" của lần trước vẫn giữ (xem TestIBusBridgeAudit).
            self.assertEqual(ns["detect_linux_remote_session"](), ("ibus", False))

    def test_remote_url_is_decided_by_host_not_by_words_in_the_page_address(self) -> None:
        # Rà soát 02/01/2027: trang mã nguồn hay trang tìm kiếm có chữ "rustdesk", "anydesk" bị coi là phiên từ xa.
        is_remote_url = self.ns["is_remote_url"]
        for url in (
            "https://remotedesktop.google.com/access/session/1",
            "https://web.rustdesk.com/",
            "https://guac.example.com/guacamole/#/client/1",
            "http://192.168.1.5:6080/novnc/vnc.html",
        ):
            self.assertTrue(is_remote_url(url), url)
        for url in (
            "https://github.com/rustdesk/rustdesk",
            "https://www.google.com/search?q=anydesk",
            "https://github.com/novnc/noVNC",
            "https://example.com/blog?ref=teamviewer",
            "https://example.com/a/guacamole-recipe",
        ):
            self.assertFalse(is_remote_url(url), url)

    def test_atspi_context_probe(self) -> None:
        ns = self.ns
        gi_mod, repo_mod, _FakeIBus, FakeAtspi, _idles = _make_fake_gi()

        class _StateSet:
            def contains(self, st):
                return st == FakeAtspi.StateType.ACTIVE

        class _DocNode:
            def get_role(self):
                return FakeAtspi.Role.DOCUMENT_WEB

            def get_attributes(self):
                return {"DocURL": "https://remotedesktop.google.com/access/session/1"}

            def get_child_count(self):
                return 0

        class _WinNode:
            def get_state_set(self):
                return _StateSet()

            def get_role(self):
                return FakeAtspi.Role.FRAME

            def get_child_count(self):
                return 1

            def get_child_at_index(self, _i):
                return _DocNode()

        class _AppNode:
            def get_name(self):
                return "Chromium"

            def get_child_count(self):
                return 1

            def get_child_at_index(self, _i):
                return _WinNode()

        class _Desktop:
            def get_child_count(self):
                return 1

            def get_child_at_index(self, _i):
                return _AppNode()

        FakeAtspi._desktop = _Desktop()
        with mock.patch.dict(sys.modules, {"gi": gi_mod, "gi.repository": repo_mod}):
            self.assertEqual(
                ns["read_atspi_context"](),
                ("Chromium", "https://remotedesktop.google.com/access/session/1"),
            )
            FakeAtspi._desktop = None
            self.assertEqual(ns["read_atspi_context"](), ("", ""))

    def test_ibus_engine_full_lifecycle_mocked(self) -> None:
        ns = self.ns
        gi_mod, repo_mod, FakeIBus, _FakeAtspi, idle_callbacks = _make_fake_gi()
        created_engines: list = []

        # Bắt lấy lớp EnViIBusEngine khi `run_ibus_engine()` đăng ký nó.
        orig_add = FakeIBus.Factory.add_engine
        engine_cls_holder: list = []

        def _capture_type_from_name(name):
            return name

        # Chạy `run_ibus_engine()` với giả lập Bus/MainLoop và lấy ra lớp thực qua `__subclasses__`.
        fake_proc = _FakeDaemonProc()
        with mock.patch.dict(sys.modules, {"gi": gi_mod, "gi.repository": repo_mod}), \
             mock.patch.dict(ns, {
                 "spawn_daemon": lambda: fake_proc,
                 "detect_linux_remote_session": lambda: ("ibus", False),
                 "read_atspi_context": lambda: ("Firefox", "https://remotedesktop.google.com/access"),
                 "load_toggle_hotkey": lambda: "ctrl+shift",
                 "load_macro_in_english": lambda: False,
             }), \
             mock.patch.object(ns["signal"], "SIGUSR1", 10, create=True), \
             mock.patch("signal.signal") as m_sig:
            before = set(FakeIBus.Engine.__subclasses__())
            ns["run_ibus_engine"]()
            after = set(FakeIBus.Engine.__subclasses__()) - before
            self.assertEqual(len(after), 1)
            EngineCls = next(iter(after))
            engine_cls_holder.append(EngineCls)
            # Kích hoạt thử trình xử lý SIGUSR1 đã đăng ký.
            sig_handler = m_sig.call_args[0][1]

            with mock.patch("select.select", side_effect=lambda r, w, x, t: (r, [], [])):
                eng = EngineCls()
                created_engines.append(eng)

                # 1. Ô mật khẩu tới TRƯỚC focus_in không được bị xóa cờ `_is_password`.
                eng.do_set_content_type(FakeIBus.InputPurpose.PASSWORD, 0)
                self.assertTrue(eng._is_password)
                eng.do_focus_in()
                self.assertTrue(eng._is_password)
                # Rà soát 02/01/2027: daemon chỉ có một cờ Việt/Anh chung, nên mỗi lần đổi app phải
                # gửi lại chế độ đã nhớ của app đó, nếu không cầu nối nghĩ "Việt" mà daemon trả PASS.
                self.assertIn("MODE 1", fake_proc.commands)
                eng._app_vn[eng._app_token] = False
                fake_proc.commands.clear()
                eng.do_focus_in()
                self.assertIn("MODE 0", fake_proc.commands)
                self.assertLess(fake_proc.commands.index("MODE 0"), [c.startswith("FOCUS ") for c in fake_proc.commands].index(True))
                eng._app_vn[eng._app_token] = True
                eng.do_focus_in()
                # Chờ luồng AT-SPI đẩy callback vào GLib.idle_add rồi chạy nó.
                for _ in range(30):
                    if idle_callbacks:
                        break
                    import time as _t
                    _t.sleep(0.01)
                for fn, args in list(idle_callbacks):
                    fn(*args)
                idle_callbacks.clear()
                self.assertTrue(eng._is_remote)
                self.assertEqual(eng._app_token, "linux-remote")

                # 2. Chuyển sang ô thường và gõ PREEDIT / COMMIT / BACKSPACE / SPACE / ENTER / HIDE / NOOP.
                eng.do_focus_out()
                self.assertFalse(eng._is_password)
                eng._is_remote = False
                eng._app_token = "gedit"
                fake_proc._responses = [
                    "PREEDIT|vi",
                    "PREEDIT|",
                    "COMMIT|việt ",
                    "HIDE",
                    "NOOP",
                    "PREEDIT|ca",
                    "COMMIT|cá",
                    "PREEDIT|de",
                    "PASS",
                ]
                self.assertTrue(eng.do_process_key_event(ord("v"), 55, 0))
                self.assertEqual(eng._preedit, "vi")
                self.assertTrue(eng.do_process_key_event(FakeIBus.KEY_BackSpace, 14, 0))
                self.assertTrue(eng.do_process_key_event(FakeIBus.KEY_space, 57, 0))
                self.assertEqual(eng.committed[-1], "việt ")
                self.assertTrue(eng.do_process_key_event(ord("x"), 45, 0))
                self.assertTrue(eng.do_process_key_event(ord("y"), 21, 0))

                # Enter có COMMIT| và Enter fallback chốt preedit.
                self.assertTrue(eng.do_process_key_event(ord("c"), 46, 0))
                self.assertFalse(eng.do_process_key_event(FakeIBus.KEY_Return, 28, 0))
                self.assertEqual(eng.committed[-1], "cá")
                self.assertTrue(eng.do_process_key_event(ord("d"), 32, 0))
                self.assertFalse(eng.do_process_key_event(FakeIBus.KEY_KP_Enter, 96, 0))
                self.assertEqual(eng.committed[-1], "de")
                self.assertFalse(eng.do_process_key_event(FakeIBus.KEY_Return, 28, 0))

                # 3. Sửa dấu giữa từ bằng SURROUNDING_TEXT: cả nhánh thành công lẫn hoàn nguyên khi PASS.
                eng.client_capabilities = FakeIBus.Capabilite.SURROUNDING_TEXT
                eng.do_set_surrounding_text(FakeIBus.Text.new_from_string("xin chao"), 8, 8)
                fake_proc._responses = ["OK", "PASS"]
                self.assertFalse(eng.do_process_key_event(ord("f"), 33, 0))
                self.assertEqual(eng.deleted_surrounding[-1], (-4, 4))
                self.assertEqual(eng.committed[-1], "chao")

                # Hồi quy 26/12/2026: IBus giữ chữ xung quanh của ô trước; sang ô khác mà ứng dụng chưa gửi
                # lại thì tuyệt đối không mở "từ cũ" đó (đã thấy: gõ ở ô trống ra chữ của ô trước).
                eng.do_focus_out()
                eng.do_focus_in()
                eng._preedit = ""
                deleted_before = list(eng.deleted_surrounding)
                fake_proc._responses = ["PREEDIT|t"]
                self.assertTrue(eng.do_process_key_event(ord("t"), 20, 0))
                self.assertEqual(eng.deleted_surrounding, deleted_before)
                self.assertEqual(eng._preedit, "t")
                eng._preedit = ""

                # 4. Phím tắt Ctrl+Shift chuyển V/E và phím tắt tùy chỉnh Alt+Z.
                eng._preedit = "tam"
                M = FakeIBus.ModifierType
                self.assertFalse(eng.do_process_key_event(FakeIBus.KEY_Control_L, 29, M.SHIFT_MASK))
                self.assertTrue(eng._ctrl_shift_armed)
                self.assertFalse(eng.do_process_key_event(FakeIBus.KEY_Control_L, 29, M.RELEASE_MASK))
                self.assertFalse(eng._vn_enabled)
                self.assertEqual(eng.committed[-1], "tam")
                # Đang tắt tiếng Việt thì phím đi thẳng.
                self.assertFalse(eng.do_process_key_event(ord("a"), 30, 0))
                eng._toggle_hotkey = "alt+z"
                self.assertTrue(eng.do_process_key_event(ord("z"), 44, M.MOD1_MASK))
                self.assertTrue(eng._vn_enabled)

                # Ctrl+C chốt preedit rồi trả False để app nhận phím tắt.
                eng._preedit = "abc"
                self.assertFalse(eng.do_process_key_event(ord("c"), 46, M.CONTROL_MASK))
                self.assertEqual(eng.committed[-1], "abc")

                # 5. SIGUSR1 reload + disable + reset + timeout mất daemon (kill fallback) + destroy.
                sig_handler(10, None)
                for fn, args in list(idle_callbacks):
                    fn(*args)
                idle_callbacks.clear()
                eng._preedit = "danggo"
                eng.do_disable()
                self.assertEqual(eng.committed[-1], "danggo")
                eng._preedit = "chao"
                eng.do_reset()
                self.assertEqual(eng.committed[-1], "chao")

                # Giả lập daemon treo vượt ANSWER_TIMEOUT_S và cần kill().
                hanging = _FakeDaemonProc(kill_needed=True)
                eng._proc = hanging
                eng._preedit = "giulai"
                with mock.patch("select.select", return_value=([], [], [])):
                    self.assertEqual(eng._send("CHAR a"), "PASS")
                self.assertTrue(hanging.killed)
                self.assertEqual(eng.committed[-1], "giulai")
                eng.do_destroy()
                self.assertTrue(eng.destroyed)
                self.assertEqual(ns["unescape_ipc"](r"C:\\new\\readme\nline2"), "C:\\new\\readme\nline2")


class _TaggedDaemon(_FakeDaemonProc):
    """Bộ lõi giả trả lời đúng kiểu bản thật: lệnh có mã `#<số>` thì câu trả lời mang lại mã đó.
    Câu trả lời nằm chờ trong `pending` cho tới khi cầu nối đọc, như dữ liệu nằm trong ống."""

    def __init__(self, replies: dict[str, str]) -> None:
        super().__init__()
        self.pending: list[str] = []
        self._replies = replies

    def write(self, data: str) -> int:
        super().write(data)
        cmd, tag = data.strip(), ""
        if cmd.startswith("#"):
            tag, _, cmd = cmd.partition(" ")
            tag += " "
        reply = self._replies.get(cmd, self._replies.get(cmd.split(" ")[0], "PASS"))
        self.pending.append(f"{tag}{reply}\n")
        return len(data)

    def readline(self) -> str:
        return self.pending.pop(0) if self.pending else ""


class TestIBusBridgeAudit(unittest.TestCase):
    """Ca hồi quy cho các lỗi của đợt rà soát 02/01/2027 ở cầu nối IBus."""

    def setUp(self) -> None:
        self.ns = _load_ibus_module()

    def _engine(self, proc, select_fn=None, **ns_overrides):
        """Dựng một EnViIBusEngine trên `gi` giả; trả về (engine, FakeIBus, hàm dọn)."""
        ns = self.ns
        gi_mod, repo_mod, FakeIBus, _atspi, _idles = _make_fake_gi()
        stack = contextlib.ExitStack()
        stack.enter_context(mock.patch.dict(sys.modules, {"gi": gi_mod, "gi.repository": repo_mod}))
        stack.enter_context(mock.patch.dict(ns, {
            "spawn_daemon": lambda: proc,
            "detect_linux_remote_session": lambda: ("gedit", False),
            "read_atspi_context": lambda: ("", ""),
            "load_toggle_hotkey": lambda: "ctrl+shift",
            "load_macro_in_english": lambda: False,
            **ns_overrides,
        }))
        stack.enter_context(mock.patch("signal.signal"))
        stack.enter_context(mock.patch("select.select", side_effect=select_fn or (lambda r, w, x, t: (r, [], []))))
        self.addCleanup(stack.close)
        before = set(FakeIBus.Engine.__subclasses__())
        ns["run_ibus_engine"]()
        (engine_cls,) = set(FakeIBus.Engine.__subclasses__()) - before
        return engine_cls(), FakeIBus

    def test_late_daemon_answer_is_dropped_not_read_for_the_next_command(self) -> None:
        # Máy bận lúc khởi động: câu trả lời đầu tiên của bộ lõi đến sau hạn chờ 0,6 giây và nằm lại trong
        # ống. Trước đây mọi lệnh sau đó đọc nhầm câu trả lời của lệnh trước, lệch mãi không hết.
        proc = _TaggedDaemon({"TZ": "OK", "FOCUS": "EPOCH|2", "CHAR v": "PREEDIT|v", "CHAR i": "PREEDIT|vi"})
        late = {"left": 1}

        def slow_select(readers, _w, _x, _timeout):
            if late["left"] > 0:
                late["left"] -= 1
                return ([], [], [])
            return (readers, [], []) if proc.pending else ([], [], [])

        eng, _ibus = self._engine(proc, slow_select)
        self.assertTrue(proc.commands[0].startswith("#"), "lệnh phải mang mã yêu cầu")
        self.assertEqual(eng._send("CHAR v"), "PREEDIT|v")
        self.assertEqual(eng._send("CHAR i"), "PREEDIT|vi")
        self.assertEqual(proc.pending, [], "không để sót câu trả lời nào trong ống")
        self.assertFalse(proc.terminated, "trả lời chậm lúc khởi động không phải lý do tắt bộ lõi")

    def test_reply_matching_is_by_request_id(self) -> None:
        match_reply = self.ns["match_reply"]
        self.assertEqual(self.ns["tag_request"](7, "CHAR a"), "#7 CHAR a")
        self.assertEqual(match_reply(7, "#7 PREEDIT|a\n"), ("mine", "PREEDIT|a"))
        self.assertEqual(match_reply(7, "#6 OK\n"), ("stale", "OK"))
        self.assertEqual(match_reply(7, "#7 COMMIT|#1 x \n"), ("mine", "COMMIT|#1 x "))
        # Bộ lõi bản cũ không biết mã yêu cầu: vẫn dùng được câu trả lời, không coi là rác.
        self.assertEqual(match_reply(7, "PREEDIT|a\n"), ("legacy", "PREEDIT|a"))
        self.assertEqual(match_reply(7, "#x PASS\n"), ("legacy", "#x PASS"))

    def test_macros_in_english_mode_still_reach_the_daemon(self) -> None:
        # "Dùng gõ tắt cả khi gõ tiếng Anh" trước đây vô tác dụng trên Linux: cầu nối trả phím về ứng dụng
        # ngay khi tắt tiếng Việt, bộ lõi không bao giờ thấy phím để khớp gõ tắt.
        proc = _FakeDaemonProc()
        eng, _ibus = self._engine(proc, load_macro_in_english=lambda: True)
        eng.do_focus_in()
        eng._vn_enabled = False
        proc.commands.clear()
        proc._responses = ["PREEDIT|v", "PREEDIT|vn", "COMMIT|Việt Nam "]
        self.assertTrue(eng.do_process_key_event(ord("v"), 47, 0))
        self.assertTrue(eng.do_process_key_event(ord("n"), 49, 0))
        self.assertTrue(eng.do_process_key_event(0x20, 57, 0))
        self.assertEqual(proc.commands, ["CHAR v", "CHAR n", "SPACE"])
        self.assertEqual(eng.committed[-1], "Việt Nam ")

        # Tắt tùy chọn thì chế độ tiếng Anh vẫn không gửi phím nào cho bộ lõi.
        off_proc = _FakeDaemonProc()
        off, _ibus = self._engine(off_proc, load_macro_in_english=lambda: False)
        off.do_focus_in()
        off._vn_enabled = False
        off_proc.commands.clear()
        self.assertFalse(off.do_process_key_event(ord("v"), 47, 0))
        self.assertEqual(off_proc.commands, [])

    def test_held_key_repeats_only_dropped_while_composing_vietnamese(self) -> None:
        proc = _FakeDaemonProc()
        eng, _ibus = self._engine(proc, load_macro_in_english=lambda: True)
        eng.do_focus_in()

        def hold(keyval: int, keycode: int, replies: list[str]) -> list[bool]:
            """Bấm rồi giữ: hai sự kiện nhấn liền nhau của cùng một phím, chưa nhả."""
            proc._responses = list(replies)
            eng._held.release(keycode)
            return [eng.do_process_key_event(keyval, keycode, 0) for _ in replies]

        # Đang gõ tiếng Việt: nhịp lặp lỡ tay vẫn bị bỏ như trước (phím thứ hai bị nuốt, không tới bộ lõi).
        proc.commands.clear()
        proc._responses = ["PREEDIT|d"]
        self.assertEqual([eng.do_process_key_event(ord("d"), 32, 0) for _ in range(2)], [True, True])
        self.assertEqual(proc.commands, ["CHAR d"])
        eng._clear_preedit()

        # Ô mật khẩu: giữ phím phải lặp bình thường.
        eng._is_password = True
        self.assertEqual(hold(ord("j"), 36, ["PASS", "PASS"]), [False, False])
        eng._is_password = False

        # Ứng dụng "luôn gõ tiếng Anh" (bộ lõi trả PASS cho phím đầu): giữ j/k trong vim phải lặp ngay.
        self.assertEqual(hold(ord("k"), 37, ["PASS", "PASS"]), [False, False])

        # Chế độ tiếng Anh có gõ tắt: bộ lõi có nhận phím nhưng người dùng đang gõ tiếng Anh, không nuốt.
        eng._vn_enabled = False
        self.assertEqual(hold(ord("l"), 38, ["PREEDIT|l", "PREEDIT|ll"]), [True, True])
        self.assertEqual(eng._preedit, "ll")

    def test_probe_timeout_uses_neutral_token_not_the_previous_app(self) -> None:
        # Hỏi cửa sổ không kịp mà giữ tên ứng dụng trước thì "luôn gõ tiếng Anh" và chế độ Việt/Anh của
        # ứng dụng trước bị áp nhầm cho cửa sổ mới. Cờ "từ xa" thì vẫn giữ để không chèn chữ sang máy kia.
        ns = self.ns
        timeout = subprocess.TimeoutExpired("xprop", 0.05)
        env = mock.patch.dict(os.environ, {"DISPLAY": ":0"}, clear=True)
        which = mock.patch("shutil.which", side_effect=lambda c: "/bin/" + c if c == "xprop" else None)
        for previous, expected in ((("kitty", False), ("ibus", False)), (("linux-remote", True), ("linux-remote", True))):
            ns["_REMOTE_CACHE_TS"], ns["_REMOTE_CACHE_VAL"] = 0.0, previous
            with env, which, mock.patch("subprocess.run", side_effect=timeout):
                self.assertEqual(ns["detect_linux_remote_session"](), expected)

    def test_surrounding_text_is_used_once_then_needs_a_fresh_copy(self) -> None:
        # Ứng dụng chỉ gửi chữ xung quanh một lần. Sau khi đã dùng nó để mở lại từ "chao", bản đó cũ rồi:
        # dùng lại sẽ xóa nhầm bốn ký tự khác đứng trước con trỏ.
        proc = _FakeDaemonProc()
        eng, FakeIBus = self._engine(proc)
        eng.do_focus_in()
        eng.client_capabilities = FakeIBus.Capabilite.SURROUNDING_TEXT
        eng.do_set_surrounding_text(FakeIBus.Text.new_from_string("xin chao"), 8, 8)
        proc._responses = ["OK", "PREEDIT|chào", "COMMIT|chào "]
        self.assertTrue(eng.do_process_key_event(ord("f"), 33, 0))
        self.assertTrue(eng.do_process_key_event(0x20, 57, 0))
        self.assertEqual(eng.deleted_surrounding, [(-4, 4)])
        proc.commands.clear()
        proc._responses = ["PREEDIT|x"]
        self.assertTrue(eng.do_process_key_event(ord("x"), 45, 0))
        self.assertEqual(eng.deleted_surrounding, [(-4, 4)], "không được xóa thêm lần nữa theo bản cũ")
        self.assertEqual(proc.commands, ["CHAR x"])
        # Ứng dụng gửi bản mới thì lại mở được từ.
        eng._clear_preedit()
        eng.do_set_surrounding_text(FakeIBus.Text.new_from_string("xin chào toan"), 13, 13)
        proc._responses = ["OK", "PREEDIT|toán"]
        self.assertTrue(eng.do_process_key_event(ord("s"), 31, 0))
        self.assertEqual(eng.deleted_surrounding[-1], (-4, 4))

    def test_symlinked_config_is_refused_like_the_rust_parser(self) -> None:
        # Bộ lõi Rust bỏ qua config.json là liên kết mềm; cầu nối đọc theo nó thì hai bên dùng hai cấu hình.
        ns = self.ns
        with tempfile.TemporaryDirectory() as td:
            real = pathlib.Path(td) / "that.json"
            real.write_text(json.dumps({"toggleHotkey": "alt+z", "macroInEnglish": True}), encoding="utf-8")
            link = pathlib.Path(td) / "config.json"
            link.symlink_to(real)
            with mock.patch("os.path.expanduser", return_value=str(link)):
                self.assertEqual(ns["load_toggle_hotkey"](), "ctrl+shift")
                self.assertFalse(ns["load_macro_in_english"]())
            with mock.patch("os.path.expanduser", return_value=str(real)):
                self.assertEqual(ns["load_toggle_hotkey"](), "alt+z")
                self.assertTrue(ns["load_macro_in_english"]())
            real.write_text(json.dumps({"macroInEnglish": True, "macroEnabled": False}), encoding="utf-8")
            with mock.patch("os.path.expanduser", return_value=str(real)):
                self.assertFalse(ns["load_macro_in_english"](), "tắt gõ tắt thì không còn gõ tắt khi gõ tiếng Anh")


def run_all() -> None:
    suite = unittest.defaultTestLoader.loadTestsFromModule(sys.modules[__name__])
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if not result.wasSuccessful():
        sys.exit(1)


if __name__ == "__main__":
    run_all()
