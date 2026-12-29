// For test_setup_look.py: a made-up setup window that nobody sees. The plugin dresses it, and its bar is painted into files.
//
//   look_paints <voxxalook.dll> <folder>      writes bar-SCALE-PERCENT-N.bmp, folder-SCALE.bmp, side-SCALE.bmp and side-SCALE-moved.bmp,
//                                             and says what became of the parts of the pages
#define UNICODE
#define COBJMACROS
#include <windows.h>
#include <commctrl.h>
#include <oleacc.h>
#include <stdio.h>
typedef struct { int flags[3]; } Flags;
typedef struct { Flags *flags; void *run, *check_name; int(__stdcall *keep)(HMODULE, void *); } Setup;
typedef void(__cdecl *Call)(HWND, int, WCHAR *, void **, Setup *);
static int __stdcall keep(HMODULE m, void *f) { return 0; }
static INT_PTR CALLBACK nothing(HWND h, UINT m, WPARAM w, LPARAM l) { return 0; }

// A dialog of a size in dialog units, in the letters that NSIS uses. Bigger letters are what a bigger scale of the screen does.
static HWND dialog(HWND in, int points, int w, int h) {
  struct { DLGTEMPLATE t; WORD menu, kind, title, points; WCHAR face[14]; } d = {{0}, 0, 0, 0, (WORD)points, L"MS Shell Dlg"};
  d.t.style = DS_SETFONT | (in ? WS_CHILD : WS_POPUP);
  d.t.cx = (short)w;
  d.t.cy = (short)h;
  return CreateDialogIndirectW(GetModuleHandleW(0), &d.t, in, nothing);
}
static HWND part(HWND in, const WCHAR *kind, int id, int x, int y, int w, int h) {
  RECT r = {x, y, w, h};
  MapDialogRect(in, &r);
  return CreateWindowW(kind, L"", WS_CHILD | WS_VISIBLE, r.left, r.top, r.right, r.bottom, in, (HMENU)(INT_PTR)id, 0, 0);
}
// What a part paints when this message asks for all of it; without a message, what stands in its window by now.
static void picture(HWND part, UINT paint, const char *name) {
  RECT r;
  BITMAPINFO info = {{sizeof(BITMAPINFOHEADER), 0, 0, 1, 32, BI_RGB}};
  BITMAPFILEHEADER head = {0x4D42, 0, 0, 0, 54};
  void *px;
  HDC dc = CreateCompatibleDC(0);
  FILE *f = fopen(name, "wb");
  GetClientRect(part, &r);
  info.bmiHeader.biWidth = r.right;
  info.bmiHeader.biHeight = -r.bottom;
  head.bfSize = 54 + 4 * r.right * r.bottom;
  SelectObject(dc, CreateDIBSection(dc, &info, DIB_RGB_COLORS, &px, 0, 0));
  if (paint) SendMessageW(part, paint, (WPARAM)dc, PRF_CLIENT);
  else {
    HDC seen = GetDC(part);
    BitBlt(dc, 0, 0, r.right, r.bottom, seen, 0, 0, SRCCOPY);
    ReleaseDC(part, seen);
  }
  GdiFlush();
  fwrite(&head, 14, 1, f);
  fwrite(&info, 40, 1, f);
  fwrite(px, 4, r.right * r.bottom, f);
  fclose(f);
  DeleteDC(dc);
}

// What a screen reader says of the bar.
static const WCHAR *spoken(HWND bar) {
  IAccessible *a;
  VARIANT itself = {VT_I4};
  BSTR name = 0;
  if (AccessibleObjectFromWindow(bar, OBJID_CLIENT, &IID_IAccessible, (void **)&a) == S_OK) IAccessible_get_accName(a, itself, &name);
  return name ? name : L"";
}

// The setup's window with NSIS's page that installs, as a screen of this scale would show it.
static HWND installing_page(int scale, HWND *inner, HWND *bar) {
  HWND outer = dialog(0, 8 * scale / 100, 331, 222);
  *inner = dialog(outer, 8 * scale / 100, 300, 140);
  part(outer, L"STATIC", 1044, 0, 0, 331, 193);
  part(outer, L"BUTTON", 1, 225, 201, 50, 14);
  part(outer, L"BUTTON", 2, 279, 201, 50, 14);
  part(*inner, L"STATIC", 1006, 24, 0, 241, 10);
  *bar = part(*inner, PROGRESS_CLASSW, 1004, 24, 10, 241, 11);
  SendMessageW(*bar, PBM_SETRANGE32, 0, 30000);
  return outer;
}
// The sentence that a person sees on it: the plugin's own, for NSIS's is hidden.
static HWND sentence(HWND inner) {
  HWND at = GetWindow(inner, GW_CHILD);
  while (at && (GetDlgCtrlID(at) || !(GetWindowLongW(at, GWL_STYLE) & WS_VISIBLE))) at = GetWindow(at, GW_HWNDNEXT);
  return at;
}
// What Windows does with a window that a person moves to a screen of another scale: every part gets a new place and size.
static void on_a_screen_of(HWND in, int from, int to) {
  HWND at;
  for (at = GetWindow(in, GW_CHILD); at; at = GetWindow(at, GW_HWNDNEXT)) {
    RECT r;
    GetWindowRect(at, &r);
    MapWindowPoints(0, in, (POINT *)&r, 2);
    SetWindowPos(at, 0, r.left * to / from, r.top * to / from, (r.right - r.left) * to / from, (r.bottom - r.top) * to / from,
      SWP_NOZORDER | SWP_NOACTIVATE);
    on_a_screen_of(at, from, to);
  }
}
static void wait(DWORD how_long) {
  const DWORD begun = GetTickCount();
  MSG m;
  for (; GetTickCount() - begun < how_long; Sleep(5)) while (PeekMessageW(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageW(&m);
}

int wmain(int n, WCHAR **say) {
  static WCHAR vars[25][64] = {L"Installing voxxa...", L"Installing voxxa"};
  static const int scales[] = {100, 150, 200}, parts[] = {0, 11100, 30000};
  HMODULE plugin;
  int s, i, k;
  SetProcessDPIAware();
  // A desktop of its own: a window can be shown there, so that Windows says what is to be painted, and nobody sees it.
  if (!SetThreadDesktop(CreateDesktopW(L"look_paints", 0, 0, 0, GENERIC_ALL, 0))) return printf("no desktop: %lu\n", GetLastError()), 1;
  InitCommonControls();
  CoInitialize(0);
  plugin = LoadLibraryW(say[1]);
  if (!plugin) return printf("it does not load: %lu\n", GetLastError()), 1;
  for (s = 0; s < 3; s++) {
    Flags flags = {{0}};
    Setup setup = {&flags, 0, 0, keep};
    HWND inner, bar, outer = installing_page(scales[s], &inner, &bar);
    ((Call)GetProcAddress(plugin, "installing"))(outer, 64, vars[0], 0, &setup);
    printf("%d error=%d name=%ls\n", scales[s], flags.flags[2], spoken(bar));
    for (i = 0; i < 3; i++) for (k = 1; k <= 2; k++) {
      char name[300];
      SendMessageW(bar, PBM_SETPOS, parts[i], 0);
      sprintf(name, "%ls/bar-%d-%d-%d.bmp", say[2], scales[s], parts[i] / 300, k);
      picture(bar, WM_PRINTCLIENT, name);
      Sleep(40);
    }
    DestroyWindow(outer);
  }
  {
    Flags flags = {{0}};
    Setup setup = {&flags, 0, 0, keep};
    HWND outer = dialog(0, 8, 331, 222); // no page in it: the plugin has nothing to dress
    ((Call)GetProcAddress(plugin, "installing"))(outer, 64, vars[0], 0, &setup);
    printf("nothing there: error=%d\n", flags.flags[2]);
  }
  for (i = 1; i <= 2; i++) { // NSIS greys both buttons, and gives Next back at the end, or Cancel when it had to stop
    Flags flags = {{0}};
    Setup setup = {&flags, 0, 0, keep};
    WCHAR says[2][64];
    HWND inner, bar, outer = installing_page(100, &inner, &bar);
    EnableWindow(GetDlgItem(outer, 1), FALSE);
    EnableWindow(GetDlgItem(outer, 2), FALSE);
    ((Call)GetProcAddress(plugin, "installing"))(outer, 64, vars[0], 0, &setup);
    wait(i == 1 ? 0 : 400); // the first time it is over before the plugin has looked once
    GetWindowTextW(sentence(inner), says[0], 64);
    SetDlgItemTextW(inner, 1006, L"NSIS's last line");
    EnableWindow(GetDlgItem(outer, i), TRUE);
    wait(400);
    GetWindowTextW(sentence(inner), says[1], 64);
    printf("%ls, then %ls\n", says[0], says[1]);
    DestroyWindow(outer);
  }
  for (i = 0; i < 2; i++) { // the folder page on a bigger scale, then on a smaller one, and the page after it
    const int from = scales[i], to = scales[1 - i];
    Flags flags = {{0}};
    Setup setup = {&flags, 0, 0, keep};
    LOGFONTW letters = {0};
    char name[300];
    HWND inner, bar, outer = installing_page(from, &inner, &bar);
    DestroyWindow(inner);
    inner = dialog(outer, 8 * from / 100, 300, 140);
    part(inner, L"EDIT", 1019, 10, 80, 210, 12);
    ((Call)GetProcAddress(plugin, "folder"))(outer, 64, vars[0], 0, &setup);
    on_a_screen_of(outer, from, to);
    sprintf(name, "%ls/folder-%d.bmp", say[2], to);
    picture(inner, WM_ERASEBKGND, name);
    DestroyWindow(inner);
    inner = dialog(outer, 8 * from / 100, 300, 140);
    part(inner, PROGRESS_CLASSW, 1004, 24, 10, 241, 11);
    ((Call)GetProcAddress(plugin, "installing"))(outer, 64, vars[0], 0, &setup);
    GetObjectW((HFONT)SendMessageW(sentence(inner), WM_GETFONT, 0, 0), sizeof letters, &letters);
    printf("from %d to %d: error=%d letters=%ld\n", from, to, flags.flags[2], -letters.lfHeight);
    DestroyWindow(outer);
  }
  for (s = 0; s < 3; s++) { // the picture beside the last page, then what stands in its window on a screen of another scale
    const int from = scales[s], to = scales[(s + 1) % 3];
    Flags flags = {{0}};
    Setup setup = {&flags, 0, 0, keep};
    char name[300];
    RECT r;
    HWND inner, side, outer = installing_page(from, &inner, &side);
    DestroyWindow(inner);
    inner = dialog(outer, 8 * from / 100, 331, 193);
    ShowWindow(inner, SW_SHOWNA);
    side = part(inner, L"STATIC", 1200, 0, 0, 109, 193);
    part(inner, L"STATIC", 1201, 120, 10, 195, 28);
    ((Call)GetProcAddress(plugin, "ready"))(outer, 64, vars[0], 0, &setup);
    sprintf(name, "%ls/side-%d.bmp", say[2], from);
    picture(side, WM_PRINTCLIENT, name);
    ShowWindow(outer, SW_SHOWNA);
    wait(100);
    GetClientRect(outer, &r);
    SetWindowPos(outer, 0, 0, 0, r.right * to / from, r.bottom * to / from, SWP_NOZORDER | SWP_NOACTIVATE);
    on_a_screen_of(outer, from, to);
    wait(100);
    sprintf(name, "%ls/side-%d-moved.bmp", say[2], to);
    picture(side, 0, name);
    printf("the last page at %d: error=%d\n", from, flags.flags[2]);
    DestroyWindow(outer);
  }
  return 0;
}
