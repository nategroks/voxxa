// The look of voxxa's setup: the mark, the paper wave and the internet window. look.nsh and cxx-library.nsh call it.
//
// It is a plugin of NSIS, the tool that makes the setup, so it is 32-bit. Its C library and its pictures are inside it: the PC
// may be the very one that lacks Microsoft's library. The pages stay NSIS's own; this file only moves their parts and paints.
//
// Three rules:
//  - Texts come in NSIS's variables $0 to $2, never over its stack. When this file does not load, NSIS goes on with the next
//    line, and whatever waits on the stack would be taken for something else.
//  - While files are installed nothing here reads or writes a variable. NSIS installs on a thread of its own, and both would
//    use the same ones. The movement hangs on a timer of the window.
//  - Whatever does not work sets NSIS's error flag and changes nothing. The setup then shows its plain page and goes on.
#define WIN32_LEAN_AND_MEAN
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <objidl.h>
#include <commctrl.h>
#include <math.h>

// What NSIS hands to a plugin (nsis/api.h), as far as we need it.
typedef struct {
  struct { int autoclose, all_user_var, exec_error; } *flags;
  int(__stdcall *run)(int, HWND);
  void(__stdcall *check_name)(WCHAR *);
  int(__stdcall *keep_loaded)(HMODULE, UINT_PTR(__cdecl *)(int));
} Setup;
#define CALLED_BY_SETUP(name) \
  __declspec(dllexport) void __cdecl name(HWND setup, int size, WCHAR *vars, void **stack, Setup *nsis)
#define TEXT_IN(n) (vars + (n) * size)
#define FAILED_HERE { nsis->flags->exec_error = 1; return; }

// Windows' own GDI+ draws the mark and the discs. Its header is for C++ only.
typedef struct { UINT version; void *debug; BOOL no_thread, no_codecs; } GdipStart;
int __stdcall GdiplusStartup(ULONG_PTR *, GdipStart *, void *);
void __stdcall GdiplusShutdown(ULONG_PTR);
int __stdcall GdipLoadImageFromStream(void *, void **);
int __stdcall GdipDisposeImage(void *);
int __stdcall GdipCreateFromHDC(HDC, void **);
int __stdcall GdipDeleteGraphics(void *);
int __stdcall GdipSetInterpolationMode(void *, int);
int __stdcall GdipSetPixelOffsetMode(void *, int);
int __stdcall GdipSetSmoothingMode(void *, int);
int __stdcall GdipDrawImageRectRect(void *, void *, float, float, float, float, float, float, float, float, int, void *, void *, void *);
int __stdcall GdipCreateSolidFill(DWORD, void **);
int __stdcall GdipDeleteBrush(void *);
int __stdcall GdipFillEllipse(void *, void *, float, float, float, float);
int __stdcall GdipTranslateWorldTransform(void *, float, float, int);
int __stdcall GdipRotateWorldTransform(void *, float, int);
int __stdcall GdipScaleWorldTransform(void *, float, float, int);
int __stdcall GdipResetWorldTransform(void *);
__declspec(dllimport) IUnknown *__stdcall SHCreateMemStream(const BYTE *, UINT);

enum { TICK = 1, NEXT = 1, CANCEL = 2, BACK = 3, BROWSE = 1001, BAR = 1004, SENTENCE = 1006, FOLDER = 1019, FULL_PAGE = 1044, SIDE = 1200, TITLE };
#define INK RGB(0x1b, 0x24, 0x26)
#define PAPER_WHITE ((HBRUSH)GetStockObject(WHITE_BRUSH))

static HINSTANCE self;
static ULONG_PTR gdip;
static void *lockup;            // public/voxxa-lockup.png: the mark above the word
static float across, down;      // pixels for one pixel of the drawing, which is at 100 %
static HWND page, bar, label, hidden[32];
static HFONT small_font, big_font;
static BOOL moving, installing_now;
static float standing = 1.7f;   // the moment of the wave that a still picture shows
static LARGE_INTEGER ticks_a_second, begun;
static struct { HDC dc; HBITMAP bits; HGDIOBJ before; unsigned *px; int w, h; LARGE_INTEGER painted; } sheet;

static float seconds_since(LARGE_INTEGER from) {
  LARGE_INTEGER now;
  QueryPerformanceCounter(&now);
  return (float)((double)(now.QuadPart - from.QuadPart) / (double)ticks_a_second.QuadPart);
}
static float moment(void) { return moving ? standing + seconds_since(begun) : standing; }
static void stand_still(void) { standing = moment(); moving = FALSE; }

// The picture that is painted on before it goes to the window.
static BOOL sheet_of(HDC like, int w, int h) {
  BITMAPINFO info = {{sizeof(BITMAPINFOHEADER), w, -h, 1, 32, BI_RGB}};
  if (sheet.dc && sheet.w == w && sheet.h == h) return TRUE;
  if (sheet.dc) { SelectObject(sheet.dc, sheet.before); DeleteObject(sheet.bits); DeleteDC(sheet.dc); }
  sheet.dc = 0;
  sheet.painted.QuadPart = 0;
  if (w < 1 || h < 1 || !(sheet.bits = CreateDIBSection(like, &info, DIB_RGB_COLORS, (void **)&sheet.px, 0, 0))) return FALSE;
  sheet.dc = CreateCompatibleDC(like);
  sheet.before = SelectObject(sheet.dc, sheet.bits);
  sheet.w = w;
  sheet.h = h;
  return TRUE;
}

// ---- the paper wave: nine sheets, each before the last, by arithmetic, so it is sharp at every size
#define SHEETS 9
static const unsigned char COLOURS[SHEETS + 1][3] = { // the ground, then the sheets from back to front
  {0x9f, 0xdc, 0xd2}, {0x35, 0xae, 0xb4}, {0xf7, 0xd9, 0xc4}, {0x7f, 0xcf, 0xc4}, {0xf3, 0xdd, 0x9c},
  {0x12, 0x92, 0x9c}, {0xf4, 0xb4, 0x98}, {0xbf, 0xe5, 0xd2}, {0x2a, 0xa3, 0xa9}, {0x0b, 0x7f, 0x8b}};
static const float NOT_YET[3] = {0xf3, 0xeb, 0xdc};
static const float STRIP[4][3] = {{0x1a, 0x9f, 0xa6}, {0x9b, 0xdd, 0xcd}, {0xf3, 0xe3, 0xcc}, {0xf9, 0xbf, 0xa5}}; // from left to right
static const float TONE[SHEETS + 1] = {1.f, .95f, 1.03f, .98f, 1.05f, .91f, 1.01f, 1.05f, .96f, .91f};
static const float DARK[3] = {0x1b, 0x24, 0x26};
static float within(float v, float low, float high) { return v < low ? low : v > high ? high : v; }
static unsigned dot(const float *c) { return (unsigned)(c[0] + .5f) << 16 | (unsigned)(c[1] + .5f) << 8 | (unsigned)(c[2] + .5f); }
// How far the edge of sheet `k` swings up and down at `u`, at the moment `t`.
static float swing(int k, float u, float t) {
  const float way = k & 1 ? 1.f : -1.f;
  return sinf(u * (.55f + .07f * k) + 1.9f * k + t * (.55f + .05f * k) * way)
    + .55f * sinf(u * (1.25f - .06f * k) + 4.1f * k - .62f * t) + .18f * sinf(3.1f * u + 2.3f * k + .9f * t * way);
}

// `done` is the part that is finished, 0 to 1. The strip on the folder page is the same wave in other colours.
static void paint_wave(unsigned *px, int w, int h, float t, float done, BOOL as_strip) {
  const float H = (float)h, edge = done * w, line = 1.5f * H / 32.f, r = as_strip ? H / 7.f : H / 2.f, reach = H * .2f;
  int x, y, k, i;
  for (x = 0; x < w; x++) {
    const float X = x + .5f, u = X / H, late = within(X - edge + .5f, 0, 1);
    float top[SHEETS + 1], tint[3];
    for (k = 1; k <= SHEETS; k++) // the paper that is not done yet lies still
      top[k] = H * ((k - .35f) / SHEETS + .115f * swing(k, u, X < edge ? t : 0));
    for (i = 0; i < 3; i++) {
      const float at = 3.f * X / w;
      const int from = min((int)at, 2);
      tint[i] = STRIP[from][i] + (STRIP[from + 1][i] - STRIP[from][i]) * (at - from);
    }
    for (y = 0; y < h; y++) {
      const float Y = y + .5f, dx = X - within(X, r, w - r), dy = Y - within(Y, r, H - r);
      const float inside = r - sqrtf(dx * dx + dy * dy); // from the rounded outline inwards
      float near_top = 1e6f, shade, light, ink, cover, colour[3];
      int front = 0, behind;
      for (k = 1; k <= SHEETS; k++) if (Y >= top[k] - .5f) front = k;
      for (k = front + 1; k <= SHEETS; k++) near_top = min(near_top, top[k] - Y);
      shade = near_top < reach ? (1 - near_top / reach) * (1 - near_top / reach) : 0; // the shadow of the sheets before it
      light = front ? within(1 - (Y - top[front]) / (H * .035f + .8f), 0, 1) : 0;     // the cut edge
      cover = front ? within(Y - top[front] + .5f, 0, 1) : 1;
      for (behind = front - 1; behind > 0 && Y < top[behind]; behind--) ;
      for (i = 0; i < 3; i++) {
        float c = as_strip ? tint[i] * TONE[front] : COLOURS[front][i];
        const float b = (as_strip ? tint[i] * TONE[max(behind, 0)] : COLOURS[max(behind, 0)][i]) * .6f;
        c = within(c * (1 - (as_strip ? .3f : .42f) * shade), 0, 255);
        c = b + (c + (255 - c) * .3f * light - b) * cover;
        colour[i] = c + (NOT_YET[i] * (1 - .12f * shade) + (255 - NOT_YET[i]) * .5f * light - c) * late;
      }
      // The number is in the ink: a line at the edge of what is done, with a soft shadow, and the outline.
      if (!as_strip && done > 0 && done < 1) {
        const float past = X - edge;
        shade = past > 0 && past < H * .4f ? .2f * (1 - past / (H * .4f)) : 0;
        ink = within(line / 2 - fabsf(past) + .5f, 0, 1);
        for (i = 0; i < 3; i++) colour[i] = colour[i] * (1 - shade) * (1 - ink) + 30.f * ink;
      }
      ink = as_strip ? 0 : within(line - inside + .5f, 0, 1);
      cover = within(inside + .5f, 0, 1);
      for (i = 0; i < 3; i++) colour[i] = 255 + (colour[i] + (DARK[i] - colour[i]) * ink - 255) * cover; // on the white page
      px[y * w + x] = dot(colour);
    }
  }
  QueryPerformanceCounter(&sheet.painted);
}

// Paints less than 20 ms apart show the last picture again: many small files would else paint without an end.
static void wave_to(HDC dc, int x, int y, int w, int h, float done, BOOL as_strip) {
  if (!sheet_of(dc, w, h)) return;
  if (!moving || !sheet.painted.QuadPart || seconds_since(sheet.painted) > .02f)
    paint_wave(sheet.px, w, h, moment(), done, as_strip);
  BitBlt(dc, x, y, w, h, sheet.dc, 0, 0, SRCCOPY);
}

// ---- the mark
// The picture is 480 x 398: the ring from 100,1 to 380,281 and the word from 0,301 to 480,396.
static void part_of_lockup(HDC dc, float x, float y, float w, float h, float from_x, float from_y, float from_w, float from_h) {
  void *g;
  if (GdipCreateFromHDC(dc, &g)) return;
  GdipSetInterpolationMode(g, 7); // the best one, for a smaller picture
  GdipSetPixelOffsetMode(g, 2);
  GdipDrawImageRectRect(g, lockup, x * across, y * down, w * across, h * down, from_x, from_y, from_w, from_h, 2, 0, 0, 0);
  GdipDeleteGraphics(g);
}

// ---- the pages
// The picture beside the last page: the ring, and three sheets of the wave that lie still on cream. side.bmp is the same at 100 %,
// for a page that this file does not dress.
static void side_to(HDC dc, int w, int h) {
  static const int which[3] = {6, 3, 5};
  static const float lies[3] = {225.9f, 250, 279}; // how far down, at 100 %
  const float one = h / 314.f;
  const int ring = (int)(114 * one + .5f); // on whole pixels: between two of them its edge would be cut
  int x, y, n, i;
  if (!sheet_of(dc, w, h)) return;
  for (x = 0; x < w; x++) {
    float top[3];
    for (n = 0; n < 3; n++) top[n] = one * (lies[n] + 11.9f * swing(which[n], (x + .5f) / one / 92, 2));
    for (y = 0; y < h; y++) {
      float colour[3] = {0xf8, 0xf0, 0xe2};
      for (n = 0; n < 3; n++) {
        const float under = y + .5f - top[n], shade = within(1 + under / one / 15, 0, 1);
        const float cover = within(under + .5f, 0, 1), light = .4f * within(.85f * one + .5f - fabsf(under), 0, 1);
        for (i = 0; i < 3; i++) {
          colour[i] += (DARK[i] - colour[i]) * .3f * shade * shade;
          colour[i] += (COLOURS[which[n]][i] - colour[i]) * cover;
          colour[i] += (255 - colour[i]) * light;
        }
      }
      sheet.px[y * w + x] = dot(colour);
    }
  }
  part_of_lockup(sheet.dc, (w - ring) / 2 / across, (int)(44 * one + .5f) / down, ring / across, ring / down, 100, 1, 280, 280);
  BitBlt(dc, 0, 0, w, h, sheet.dc, 0, 0, SRCCOPY);
}
static WCHAR trial(void) { // for pictures of a trial setup only: nobody has to change a setting of Windows for them
  WCHAR say[16] = {0};
#ifdef TRIAL
  GetEnvironmentVariableW(L"VOXXALOOK_TRIAL", say, 16);
#endif
  return say[0];
}
static BOOL high_contrast(void) {
  HIGHCONTRASTW how = {sizeof how};
  if (trial() == L'c') return TRUE;
  return SystemParametersInfoW(SPI_GETHIGHCONTRAST, sizeof how, &how, 0) && how.dwFlags & HCF_HIGHCONTRASTON;
}
static BOOL animations_on(void) {
  BOOL on = TRUE;
  if (trial()) return trial() == L'm';
  return !SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &on, 0) || on;
}
static HFONT segoe(int high, int weight) {
  return CreateFontW(-(int)(high * down + .5f), 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, L"Segoe UI");
}
// The part of the window that a page fills is 497 x 314 pixels at 100 %. Windows makes both bigger or smaller with the scale of
// the screen, also when a person moves the window to another one.
static void measure(int w, int h) {
  if (down == h / 314.f) return;
  across = w / 497.f;
  down = h / 314.f;
  small_font = segoe(12, FW_NORMAL); // the old two stay: parts of the page may still write with them
  big_font = segoe(20, FW_NORMAL);
}
// The page that has this part. While one page is made, the one before it may still be there.
static HWND page_with(HWND setup, int part) {
  HWND found = 0;
  while ((found = FindWindowExW(setup, found, L"#32770", 0)) != 0 && !GetDlgItem(found, part)) ;
  return found;
}
// A screen reader takes the name of a part from the words right before it.
static void names(HWND words, HWND part) { SetWindowPos(part, words, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
static void put(HWND part, int x, int y, int w, int h, HFONT font) {
  SetWindowPos(part, 0, (int)(x * across + .5f), (int)(y * down + .5f), (int)(w * across + .5f), (int)(h * down + .5f),
    SWP_NOZORDER | SWP_NOACTIVATE);
  SendMessageW(part, WM_SETFONT, (WPARAM)font, TRUE);
}
static UINT_PTR __cdecl nsis_says(int what) {
  if (what == 0 && gdip) { // NSIS lets go of us, after its last window
    GdipDisposeImage(lockup);
    GdiplusShutdown(gdip);
    gdip = 0;
  }
  return 0;
}

// Everything that can go wrong goes wrong here, before a page is changed.
static BOOL ready_for(HWND setup, Setup *nsis) {
  RECT all;
  if (high_contrast() || !GetClientRect(GetDlgItem(setup, FULL_PAGE), &all) || !all.right || !all.bottom) return FALSE;
  QueryPerformanceFrequency(&ticks_a_second);
  if (!gdip) {
    GdipStart how = {1};
    HRSRC at = FindResourceW(self, MAKEINTRESOURCEW(1), RT_RCDATA);
    IUnknown *png = at ? SHCreateMemStream(LockResource(LoadResource(self, at)), SizeofResource(self, at)) : 0;
    if (!png) return FALSE;
    if (GdiplusStartup(&gdip, &how, 0)) gdip = 0;
    else if (GdipLoadImageFromStream(png, &lockup)) { GdiplusShutdown(gdip); gdip = 0; }
    png->lpVtbl->Release(png);
    if (!gdip) return FALSE;
    nsis->keep_loaded(self, nsis_says);
  }
  measure(all.right, all.bottom);
  QueryPerformanceCounter(&begun);
  standing = 1.7f;
  moving = animations_on();
  return TRUE;
}

static LRESULT white(UINT m, WPARAM w) {
  if (m == WM_CTLCOLORSTATIC) { SetTextColor((HDC)w, INK); SetBkColor((HDC)w, RGB(255, 255, 255)); }
  return (LRESULT)PAPER_WHITE;
}
static LRESULT CALLBACK row_proc(HWND h, UINT m, WPARAM w, LPARAM l, UINT_PTR id, DWORD_PTR d) {
  if (m == WM_CTLCOLORDLG || m == WM_CTLCOLORSTATIC || m == WM_CTLCOLORBTN) return white(m, w);
  return DefSubclassProc(h, m, w, l);
}

static LRESULT CALLBACK page_proc(HWND, UINT, WPARAM, LPARAM, UINT_PTR, DWORD_PTR);
static void end_of_install(void) {
  WCHAR text[512];
  SIZE size = {0};
  HDC dc = GetDC(label);
  installing_now = FALSE;
  stand_still();
  // NSIS's own last line: done, or what went wrong, which may need a second line.
  SelectObject(dc, small_font);
  GetTextExtentPoint32W(dc, text, GetDlgItemTextW(page, SENTENCE, text, 512), &size);
  ReleaseDC(label, dc);
  SetWindowTextW(label, text);
  if (size.cx > 455 * across) put(label, 21, 161, 455, 32, small_font);
  ShowWindow(GetDlgItem(GetParent(page), BACK), SW_HIDE);
  InvalidateRect(bar, 0, FALSE);
}
// The page is over: the next one may want NSIS's head again.
static void let_go(void) {
  int i;
  if (!page) return;
  KillTimer(page, TICK);
  for (i = 0; i < 32 && hidden[i]; i++) ShowWindow(hidden[i], SW_SHOWNA);
  ZeroMemory(hidden, sizeof hidden);
  RemoveWindowSubclass(GetParent(page), row_proc, 1);
  RemoveWindowSubclass(page, page_proc, 1);
  page = bar = label = 0;
}
static LRESULT CALLBACK page_proc(HWND h, UINT m, WPARAM w, LPARAM l, UINT_PTR id, DWORD_PTR d) {
  const int x = (int)(21 * across + .5f), y = (int)(182 * down + .5f); // where the wave on the folder page is
  const int wide = (int)(476 * across + .5f) - x, high = (int)(211 * down + .5f) - y;
  switch (m) {
  case WM_CTLCOLORDLG: case WM_CTLCOLORSTATIC: return white(m, w);
  case WM_ERASEBKGND: {
    RECT all;
    GetClientRect(h, &all);
    FillRect((HDC)w, &all, PAPER_WHITE);
    if (bar) part_of_lockup((HDC)w, 158, 13, 181, 150, 0, 0, 480, 398);
    else part_of_lockup((HDC)w, 21, 13, 116, 96, 0, 0, 480, 398);
    if (!bar) wave_to((HDC)w, x, y, wide, high, 1, TRUE);
    return 1; }
  case WM_TIMER:
    if (w != TICK) break;
    if (!bar) {
      HDC dc = GetDC(h);
      wave_to(dc, x, y, wide, high, 1, TRUE);
      ReleaseDC(h, dc);
    } else {
      // NSIS greys both buttons before it calls us, and gives one of them back at the end. That may be before the first tick.
      const BOOL over = IsWindowEnabled(GetDlgItem(GetParent(h), NEXT)) || IsWindowEnabled(GetDlgItem(GetParent(h), CANCEL));
      if (over && installing_now) end_of_install();
      if (moving) InvalidateRect(bar, 0, FALSE);
    }
    return 0;
  // A screen of another scale: Windows moves the parts, and the paint goes along.
  case WM_SIZE: measure(LOWORD(l), HIWORD(l)); InvalidateRect(h, 0, TRUE); break;
  case WM_NCDESTROY: let_go();
  }
  return DefSubclassProc(h, m, w, l);
}

// White, without NSIS's head and the lines around the page. The buttons stay Windows' own.
static void clear_around(HWND setup, HWND inner) {
  HWND part;
  int n = 0;
  for (part = GetWindow(setup, GW_CHILD); part; part = GetWindow(part, GW_HWNDNEXT)) {
    WCHAR kind[8];
    GetClassNameW(part, kind, 8);
    if (n < 32 && part != inner && lstrcmpiW(kind, L"Button") && GetWindowLongW(part, GWL_STYLE) & WS_VISIBLE) {
      hidden[n++] = part;
      ShowWindow(part, SW_HIDE);
    }
  }
  ShowWindow(GetDlgItem(setup, BACK), SW_HIDE); // nothing to go back to: grey on every other page
  SendDlgItemMessageW(setup, NEXT, WM_SETFONT, (WPARAM)small_font, TRUE);
  SendDlgItemMessageW(setup, CANCEL, WM_SETFONT, (WPARAM)small_font, TRUE);
  SetWindowSubclass(setup, row_proc, 1, 0);
  InvalidateRect(setup, 0, TRUE);
}

// The page that has this part, over the whole window.
static BOOL take_page(HWND setup, int part, Setup *nsis) {
  HWND inner = page_with(setup, part), full = GetDlgItem(setup, FULL_PAGE);
  RECT r;
  if (!inner || !full || !ready_for(setup, nsis)) return FALSE;
  let_go();
  clear_around(setup, inner);
  GetWindowRect(full, &r);
  MapWindowPoints(0, setup, (POINT *)&r, 2);
  SetWindowPos(inner, 0, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
  page = inner;
  SetWindowSubclass(page, page_proc, 1, 0);
  return TRUE;
}

// NSIS's folder page. $0 is the sentence over the folder, $1 the word on the button.
CALLED_BY_SETUP(folder) {
  if (!take_page(setup, FOLDER, nsis)) FAILED_HERE
  SetDlgItemTextW(page, SENTENCE, TEXT_IN(0));
  SetDlgItemTextW(setup, NEXT, TEXT_IN(1));
  ShowWindow(GetDlgItem(page, 1020), SW_HIDE); // the frame around the folder
  put(GetDlgItem(page, SENTENCE), 21, 120, 455, 17, small_font);
  put(GetDlgItem(page, FOLDER), 21, 140, 350, 23, small_font);
  put(GetDlgItem(page, BROWSE), 380, 140, 96, 23, small_font);
  names(GetDlgItem(page, SENTENCE), GetDlgItem(page, FOLDER));
  names(GetDlgItem(page, FOLDER), GetDlgItem(page, BROWSE)); // and the Tab key goes in the same order
  put(GetDlgItem(page, 1023), 21, 217, 455, 17, small_font);
  put(GetDlgItem(page, 1024), 21, 234, 455, 17, small_font);
  if (moving) SetTimer(page, TICK, 30, 0);
}

// The two parts that are painted here from edge to edge: the bar, and the picture on the last page.
static LRESULT CALLBACK painted_proc(HWND h, UINT m, WPARAM w, LPARAM l, UINT_PTR id, DWORD_PTR as_side) {
  if (m == WM_ERASEBKGND || m == WM_NCPAINT) return m == WM_ERASEBKGND;
  if (m == WM_SIZE) InvalidateRect(h, 0, FALSE); // else Windows asks for the new strip only, and the old picture stays beside it
  if (m == WM_PAINT || m == WM_PRINTCLIENT) {
    PAINTSTRUCT ps;
    PBRANGE range;
    RECT r;
    HDC dc = w ? (HDC)w : BeginPaint(h, &ps);
    const int pos = (int)SendMessageW(h, PBM_GETPOS, 0, 0);
    SendMessageW(h, PBM_GETRANGE, 0, (LPARAM)&range);
    GetClientRect(h, &r);
    if (as_side) side_to(dc, r.right, r.bottom);
    else wave_to(dc, 0, 0, r.right, r.bottom, range.iHigh > range.iLow ? (float)(pos - range.iLow) / (range.iHigh - range.iLow) : 0, FALSE);
    if (!w) EndPaint(h, &ps);
    return 0;
  }
  if (m == WM_NCDESTROY) RemoveWindowSubclass(h, painted_proc, 1);
  return DefSubclassProc(h, m, w, l);
}

// NSIS's page that installs. $0 is the sentence, $1 the name of the bar for a screen reader.
CALLED_BY_SETUP(installing) {
  if (!take_page(setup, BAR, nsis)) FAILED_HERE
  bar = GetDlgItem(page, BAR);
  ShowWindow(GetDlgItem(page, SENTENCE), SW_HIDE); // it names every single file; `label` has one sentence for them all
  ShowWindow(GetDlgItem(page, 1016), SW_HIDE);     // the list of them, and its button
  ShowWindow(GetDlgItem(page, 1027), SW_HIDE);
  label = CreateWindowExW(0, L"STATIC", TEXT_IN(0), WS_CHILD | WS_VISIBLE, 0, 0, 0, 0, page, 0, self, 0);
  put(label, 21, 176, 455, 17, small_font);
  names(CreateWindowExW(0, L"STATIC", TEXT_IN(1), WS_CHILD, 0, 0, 0, 0, page, 0, self, 0), bar); // not to be seen, only to be read
  SetWindowLongW(bar, GWL_EXSTYLE, GetWindowLongW(bar, GWL_EXSTYLE) & ~(WS_EX_CLIENTEDGE | WS_EX_STATICEDGE));
  SetWindowLongW(bar, GWL_STYLE, GetWindowLongW(bar, GWL_STYLE) & ~WS_BORDER);
  put(bar, 21, 196, 455, 32, small_font);
  SetWindowPos(bar, 0, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
  SetWindowSubclass(bar, painted_proc, 1, 0);
  installing_now = TRUE;
  SetTimer(page, TICK, moving ? 30 : 250, 0); // slow without movement: it only waits for the end
}

// The last page. NSIS lays it out; here it gets its picture, the white row and the letters of the others.
CALLED_BY_SETUP(ready) {
  HWND inner = page_with(setup, TITLE), part;
  if (!inner || !ready_for(setup, nsis)) FAILED_HERE
  let_go();
  clear_around(setup, inner);
  for (part = GetWindow(inner, GW_CHILD); part; part = GetWindow(part, GW_HWNDNEXT))
    SendMessageW(part, WM_SETFONT, (WPARAM)(GetDlgCtrlID(part) == TITLE ? big_font : small_font), TRUE);
  SetWindowSubclass(GetDlgItem(inner, SIDE), painted_proc, 1, TRUE);
}

// ---- the window while Microsoft's file comes: paper discs on a line
// It has a thread of its own: the download keeps the setup's thread busy, for minutes if need be.
enum { CAME = WM_APP + 1, LOST, GONE };
static HWND internet_window, heading;
static HANDLE internet_thread, there_is_a_window;
static WCHAR words[3][160];        // the title, the heading and the line under the discs
static BOOL drifting;
static LARGE_INTEGER lost_at;

static void ellipse(void *g, DWORD colour, float alpha, float x, float y, float rx, float ry) {
  void *brush;
  if (GdipCreateSolidFill((DWORD)(alpha * 255) << 24 | colour, &brush)) return;
  GdipFillEllipse(g, brush, x - rx, y - ry, 2 * rx, 2 * ry);
  GdipDeleteBrush(brush);
}
// Four groups along the line. Each disc turns, a fifth of a second after the one before; `apart` goes from 0 to 1 when the file is lost.
static void paint_discs(HDC dc, float t, float apart) {
  static const float groups[4][3] = {{.17f, 5, 34}, {.4f, 8, 62}, {.63f, 6, 48}, {.84f, 5, 32}}; // where, how many, how high
  static const DWORD paper[6] = {0x5cc4bd, 0x7fb9e6, 0xa9dcc8, 0x4aa7d8, 0xf0a9a4, 0x1f8f8d};
  const float seen = 1 - apart;
  void *g;
  int group, i, n = 0, shadow;
  if (GdipCreateFromHDC(dc, &g)) return;
  GdipSetSmoothingMode(g, 4);
  for (group = 0; group < 4; group++) for (i = 0; i < (int)groups[group][1]; i++, n++) {
    const float half = (groups[group][1] - 1) / 2, m = (i - half) / half;
    const float turn = .35f + .65f * fabsf(cosf((t - .2f * n) * 3.14159f / 2.4f)), way = fmodf(n * 2.4f, 6.28318f);
    const float r = groups[group][2] * .68f * (1 - .62f * m * m), w = 9 * turn;
    GdipResetWorldTransform(g);
    GdipScaleWorldTransform(g, across, down, 0);
    GdipTranslateWorldTransform(g, 24 + 449 * groups[group][0] + m * groups[group][1] * 4.6f + cosf(way) * apart * 70,
      160 + sinf(way) * apart * 24, 0);
    GdipRotateWorldTransform(g, apart * (way - 3) * 28, 0);
    for (shadow = 3; shadow; shadow--) ellipse(g, 0x0a323c, .07f * seen, 0, 2.5f, w + shadow, r + shadow);
    ellipse(g, paper[(i + group * 2) % 6], seen, 0, 0, w, r);
    ellipse(g, 0xffffff, .36f * seen, -2.6f * turn, 0, 5 * turn, r * .9f);
  }
  GdipDeleteGraphics(g);
}
static LRESULT CALLBACK internet_proc(HWND h, UINT m, WPARAM w, LPARAM l) {
  switch (m) {
  case WM_CTLCOLORSTATIC: return white(m, w);
  case WM_PAINT: {
    PAINTSTRUCT ps;
    RECT all, line = {(int)(24 * across), (int)(158.5f * down), (int)(473 * across), 0};
    HDC dc = BeginPaint(h, &ps);
    const float apart = drifting ? min(1, seconds_since(lost_at) / .6f) : 0;
    HBRUSH teal = CreateSolidBrush(RGB(0x2e + (int)(181 * apart), 0xa3 + (int)(70 * apart), 0x9c + (int)(78 * apart)));
    GetClientRect(h, &all);
    line.bottom = line.top + max(3, (int)(3 * down + .5f));
    if (sheet_of(dc, all.right, all.bottom)) {
      FillRect(sheet.dc, &all, PAPER_WHITE);
      part_of_lockup(sheet.dc, 24, 20, 48, 48, 99, 0, 282, 282);
      part_of_lockup(sheet.dc, 82, 33, 116, 23, 0, 301, 480, 96);
      FillRect(sheet.dc, &line, teal);
      paint_discs(sheet.dc, moment(), apart);
      BitBlt(dc, 0, 0, all.right, all.bottom, sheet.dc, 0, 0, SRCCOPY);
    }
    DeleteObject(teal);
    EndPaint(h, &ps);
    if (apart == 1) DestroyWindow(h);
    return 0; }
  case WM_TIMER: InvalidateRect(h, 0, FALSE); return 0;
  case WM_CLOSE: return 0; // the file still comes, and nobody would see it
  case CAME: ShowWindow(heading, SW_HIDE); return 0; // the internet is not in question any more
  case LOST:
    QueryPerformanceCounter(&lost_at);
    drifting = TRUE;
    if (moving) return 0;
  case GONE: DestroyWindow(h); return 0;
  case WM_DESTROY: PostQuitMessage(0); return 0;
  }
  return DefWindowProcW(h, m, w, l);
}
static HWND internet_text(int which, int y, int high, HFONT font) {
  HWND text = CreateWindowExW(0, L"STATIC", words[which], WS_CHILD | WS_VISIBLE | SS_NOPREFIX, 0, 0, 0, 0, internet_window, 0, self, 0);
  put(text, 24, y, 449, high, font);
  return text;
}
static DWORD WINAPI internet_runs(void *over) {
  WNDCLASSW kind = {0, internet_proc, 0, 0, self, 0, 0, PAPER_WHITE, 0, L"VoxxaInternet"};
  RECT r = {0, 0, (int)(497 * across + .5f), (int)(240 * down + .5f)}, there;
  MSG m;
  kind.hIcon = LoadIconW(GetModuleHandleW(0), MAKEINTRESOURCEW(103)); // the setup's own
  kind.hCursor = LoadCursorW(0, (WCHAR *)IDC_APPSTARTING);
  RegisterClassW(&kind);
  AdjustWindowRect(&r, WS_CAPTION, FALSE);
  GetWindowRect((HWND)over, &there);
  internet_window = CreateWindowExW(WS_EX_APPWINDOW, kind.lpszClassName, words[0], WS_POPUP | WS_CAPTION | WS_CLIPCHILDREN,
    (there.left + there.right - r.right + r.left) / 2, (there.top + there.bottom - r.bottom + r.top) / 2, r.right - r.left, r.bottom - r.top, 0, 0, self, 0);
  if (!internet_window) return 1;
  heading = internet_text(1, 88, 30, big_font);
  internet_text(2, 208, 17, small_font);
  if (moving) SetTimer(internet_window, TICK, 30, 0);
  SetEvent(there_is_a_window);
  ShowWindow(internet_window, SW_SHOW);
  SetForegroundWindow(internet_window);
  while (GetMessageW(&m, 0, 0, 0) > 0) DispatchMessageW(&m);
  return 0;
}

// $0 is the title, $1 the heading, $2 the line under the discs.
CALLED_BY_SETUP(internet) {
  HANDLE one_of[2];
  int i;
  if (internet_window || !ready_for(setup, nsis)) FAILED_HERE
  for (i = 0; i < 3; i++) lstrcpynW(words[i], TEXT_IN(i), 160);
  drifting = FALSE;
  one_of[0] = there_is_a_window = CreateEventW(0, TRUE, FALSE, 0);
  one_of[1] = internet_thread = CreateThread(0, 0, internet_runs, setup, 0, 0);
  if (!there_is_a_window || !internet_thread || WaitForMultipleObjects(2, one_of, FALSE, 5000) != WAIT_OBJECT_0) FAILED_HERE
}
static void end_internet(UINT how, Setup *nsis) {
  if (!internet_window) FAILED_HERE
  PostMessageW(internet_window, how, 0, 0);
  WaitForSingleObject(internet_thread, 3000);
  CloseHandle(internet_thread);
  CloseHandle(there_is_a_window);
  internet_window = 0;
}
// The file is there: the heading goes, the line stays. Then either it was all for nothing, or Microsoft's part is in.
CALLED_BY_SETUP(came) {
  if (!internet_window) FAILED_HERE
  PostMessageW(internet_window, CAME, 0, 0);
}
CALLED_BY_SETUP(lost) { end_internet(LOST, nsis); }
CALLED_BY_SETUP(gone) { end_internet(GONE, nsis); }

BOOL WINAPI DllMain(HINSTANCE module, DWORD why, void *unused) {
  if (why == DLL_PROCESS_ATTACH) { self = module; DisableThreadLibraryCalls(module); }
  return TRUE;
}
