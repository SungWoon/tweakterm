# tweakterm

[English](README.md) | 한국어

위아래 줄을 숨기고 색, 글꼴, 배경을 바꿀 수 있는 Windows 터미널입니다. Rust로 만들었고 실행 파일 하나로 동작합니다.

## 설치

64비트 Windows 10과 11용입니다. PowerShell에 아래 한 줄을 붙여 넣으면 최신 버전을 받아 온전한지 확인하고, `Win+R`의 `tw`와 시작 메뉴에 등록합니다. 업데이트도 같은 명령으로 합니다.

```
irm https://raw.githubusercontent.com/SungWoon/tweakterm/main/scripts/install.ps1 | iex
```

실행하는 내용은 [`scripts/install.ps1`](scripts/install.ps1)에서 볼 수 있습니다. 프로그램은 `%LOCALAPPDATA%\Programs\tweakterm`에 설치되고 관리자 권한은 필요하지 않습니다.

### 직접 받기

[Releases](https://github.com/SungWoon/tweakterm/releases/latest)에서 `tweakterm.exe`를 받아 실행하면 등록하지 않고도 쓸 수 있습니다. 코드 서명이 없어서 브라우저로 받은 파일은 처음 열 때 Windows가 경고할 수 있습니다. 그때는 `추가 정보` > `실행`을 누르거나, 받은 폴더에서 차단을 풉니다.

```
Unblock-File .\tweakterm.exe
```

받은 파일이 온전한지는 `Get-FileHash tweakterm.exe`의 결과를 릴리즈의 `SHA256SUMS.txt`와 비교해 확인하세요. `tw`와 시작 메뉴에 등록하려면 받은 폴더에서 실행합니다. 실행 파일을 설치 폴더에 복사하므로 받은 파일은 지워도 됩니다.

```
.\tweakterm.exe --register
```

`--unregister`는 등록을 지우고 복사한 파일은 남겨 둡니다.

## 실행 옵션

| 옵션 | 내용 |
| --- | --- |
| `--profile`, `-p` | 실행할 프로필 이름 |
| `--cwd` | 이 폴더의 탭을 엶. 이전 탭을 되살릴 때 같은 탭이 있으면 그 탭을 고름 |
| `--default-cwd` | 되살릴 탭이 없을 때의 시작 폴더 |
| `--config` | 다른 설정 파일 사용 |
| `--register`, `--unregister` | `tw`와 시작 메뉴 등록, 등록 해제 |

## 탭

탭은 제목 표시줄에 표시됩니다. `+`는 현재 탭과 같은 프로필로, `▾`는 프로필을 골라서 새 탭을 엽니다. `+`로 항상 같은 프로필을 열려면 설정의 `프로필` > `새 탭으로 열 프로필`(`newTabProfile`)에서 고릅니다. 탭은 가운데 버튼 클릭이나 `×`로 닫고, 마지막 탭을 닫으면 창도 닫힙니다. 탭을 끌면 순서가 바뀝니다. 탭 이름을 더블클릭하면 이름을 바꿀 수 있고, 비워 두면 프로그램이 정한 제목으로 돌아갑니다. 이모지는 탭 이름에서 빼고 보여 주며, 창 제목은 항상 `tweakterm`입니다. 창을 닫았다 열면 탭의 순서, 이름, 프로필, 폴더가 돌아오고 프로그램은 새로 시작합니다(`behavior.restoreTabs`로 끔). 탭을 하나씩 모두 닫거나 `exit`로 끝내면 되살리지 않습니다. 탭 아이콘은 프로필 실행 파일의 아이콘이고, 프로필의 `icon`에 `.ico`, `.png`, `.jpg`, `.exe` 경로를 적으면 그것으로 바뀝니다. 색, 배경, 투명도, 줄 숨김은 선택한 탭의 프로필을 따릅니다. 제목 표시줄을 숨기면 탭도 가려지지만 단축키로 바꿀 수 있습니다.

## 찾기와 링크

`Ctrl+Shift+F`로 지나간 출력에서 글자를 찾습니다. `Enter`는 위로, `Shift+Enter`는 아래로 이동합니다. `claude`처럼 화면 전체를 쓰는 프로그램에서는 지금 보이는 화면만 찾습니다.

`Ctrl`을 누른 채 URL을 클릭하면 브라우저로, `src/main/index.js:42` 같은 파일 경로를 클릭하면 VS Code의 해당 줄로 엽니다. 실제로 있는 파일만 링크가 됩니다. 상대 경로는 바로 위 프롬프트에 나온 폴더를 기준으로 찾습니다.

마우스를 쓰는 프로그램 안에서는 `Shift`를 누르고 끌면 글자를 선택합니다.

## 알림

기본으로 꺼져 있고, 설정의 `동작` > `작업 완료 알림`(`behavior.notifications`)으로 켭니다. 켜면 보고 있지 않은 탭에서 `claude`가 답변을 끝내거나 확인을 기다리면 탭에 주황색 점이 생기고 작업 표시줄 아이콘이 깜빡입니다. 다른 프로그램도 벨(`\a`)이나 `OSC 9`를 보내면 표시됩니다.

## 설정

제목 표시줄의 톱니바퀴나 `Ctrl+,`로 설정 화면을 엽니다. 바꾼 값은 `config.json`에 저장되고 열린 창에 바로 반영됩니다. `env`는 설정 화면에 없으므로 파일에서 고칩니다.

첫 실행 때 `%USERPROFILE%\.tweakterm\config.json`이 생깁니다. 저장하면 열린 창에 바로 반영됩니다. 잘못된 값은 창 오른쪽 아래에 표시되고 기본값이 쓰입니다.

앱의 문구는 영어로 나오고, 한국어 Windows에서는 한글로 나옵니다. 설정의 `동작` > `Language / 언어`(`behavior.language`)에서 `auto`(Windows와 같게), `en`, `ko` 중에 고릅니다. 오류 메시지는 항상 영어입니다.

`appearance`는 전체 프로필에 적용되고, `profiles.<이름>.appearance`에 쓴 값이 우선합니다.

`window`의 `cols`, `rows`는 창 크기입니다. 글자 수와 줄 수로 적고, 숨긴 줄은 세지 않습니다. 새 창은 이 크기로 열리고, 값을 바꾸면 열린 창도 그 크기로 바뀝니다.

| 키 | 내용 |
| --- | --- |
| `hideTop`, `hideBottom` | 위/아래에서 숨길 줄 수 |
| `autoHide` | 입력 상자 아래를 자동으로 숨김. 커서 아래에 있는 첫 테두리(`───`)부터 화면 끝까지 숨기며, `claude`의 상태 줄에 맞음. 메뉴가 열려 커서가 없거나 숨길 줄이 6줄을 넘으면 모두 보임. 테두리가 없는 화면에서는 `hideBottom`을 따름 |
| `autoHideKeep` | 자동으로 숨길 때 남길 줄 수(0~5). 1이면 입력 상자의 아래 테두리가 보임 |
| `revealCursor` | 커서가 있는 줄은 숨기지 않음. 아래쪽은 커서 바로 밑까지만 숨기고, 위쪽은 커서가 숨길 줄 안에 있는 동안 그 줄부터 보임 |
| `titleBar` | 제목 표시줄 표시. 숨기면 창 맨 위 여백을 끌어서 창을 옮김 |
| `padding` | 안쪽 여백(px) |
| `opacity` | 창 전체 투명도(0.2~1) |
| `backgroundImage`, `backgroundImageOpacity` | 배경 이미지 경로와 진하기 |
| `fontFamily`, `fontSize`, `lineHeight` | 글꼴. `Monoplex KR`(기본값)과 `D2Coding`은 앱에 들어 있어 설치하지 않아도 됨 |
| `cursorStyle`, `cursorBlink` | 커서 모양(`bar`, `block`, `underline`)과 깜빡임 |
| `scrollback` | 스크롤로 되돌려 볼 줄 수 |
| `colorScheme` | `colorSchemes`에 있는 색상표 이름 |

`command`, `cwd`, `icon`, `backgroundImage`에는 `%USERPROFILE%` 같은 환경 변수를 쓸 수 있습니다.

설정 화면에서 프로필의 인수는 한 줄에 공백으로 구분해 적고, 공백이 든 인수는 `"`로 묶습니다.

## 단축키

`keys`에서 바꿉니다. 글자와 숫자가 아닌 키는 `Comma`, `F11`, `ArrowUp`처럼 [KeyboardEvent.code](https://developer.mozilla.org/docs/Web/API/UI_Events/Keyboard_event_code_values) 이름을 씁니다.

| 기본값 | 동작 |
| --- | --- |
| `Ctrl+Shift+T` | 새 탭(`+`와 같음) |
| `Ctrl+Shift+W` | 탭 닫기 |
| `Ctrl+Tab`, `Ctrl+Shift+Tab` | 다음/이전 탭 |
| `Ctrl+Shift+R` | 현재 탭 이름 바꾸기 |
| `Ctrl+Shift+PageUp`, `Ctrl+Shift+PageDown` | 현재 탭을 왼쪽/오른쪽으로 옮기기 |
| `Ctrl+Shift+F` | 출력에서 찾기 |
| `Ctrl+Shift+H` | 현재 탭의 줄 숨김 켜기/끄기 |
| `Ctrl+Shift+B` | 제목 표시줄 켜기/끄기 |
| `Ctrl+Shift+M` | 창 내리기(최소화) |
| `Ctrl+Alt+U`, `Ctrl+Alt+I` | 창을 왼쪽 위/오른쪽 위 구석으로 옮기기. 크기는 그대로 |
| `Ctrl+Alt+J`, `Ctrl+Alt+K` | 창을 왼쪽 아래/오른쪽 아래 구석으로 옮기기 |
| `Ctrl+Alt+C` | 창을 화면 가운데로 옮기기 |
| `Ctrl+Alt+M` | 창을 다음 모니터의 같은 자리로 옮기기 |
| `Ctrl+Shift+N` | 같은 프로필로 새 창 |
| `Ctrl+,` | 설정 화면 열기/닫기 |
| `Ctrl+Shift+,` | 설정 파일 열기 |
| `Ctrl+Shift+C`, 선택 후 `Ctrl+C` | 복사 |
| `Ctrl+V` | 붙여넣기 |

## 지원하지 않는 것

- 글자를 이어 그리는 합자(ligature)
- 여러 글자로 된 이모지 조합

## 문의

문의와 버그 신고는 [Issues](https://github.com/SungWoon/tweakterm/issues)에 남겨 주세요.

## 빌드

Rust(MSVC)와 Visual Studio C++ 빌드 도구가 필요합니다.

```
cargo build --release
cargo test
pwsh scripts\release.ps1
```

`scripts\release.ps1`은 릴리즈에 올릴 파일을 `target\dist`에 만듭니다.

Electron으로 만든 이전 버전은 [`electron`](https://github.com/SungWoon/tweakterm/tree/electron) 브랜치에 있습니다.

## 코드 구조

- `config.rs` 설정 읽기와 검사, `options.rs` 실행 옵션
- `view.rs` 창과 입력, `draw.rs` 그리기, `strip.rs` 제목 표시줄 배치
- `language.rs` 화면 문구의 언어 선택
- `settings.rs` 설정 화면의 내용과 배치, `draw_settings.rs` 설정 화면 그리기
- `font.rs` 글꼴, `picture.rs` 배경 이미지와 아이콘, `win32.rs` 등록과 대화 상자
- `lines.rs` 여러 줄로 나뉜 출력 합치기와 찾기, `links.rs` 주소와 경로 찾기
- `tab.rs` 탭 하나, `session.rs` ConPTY 프로세스, `crop.rs` 줄 숨김
- `place.rs` 창 위치 계산
- `tabs.rs` 탭 순서와 저장, `title.rs` 제목과 프롬프트 해석

## 라이선스

[MIT](LICENSE). 앱에 넣은 글꼴은 SIL OFL 1.1이며, 라이선스는 `assets/fonts`의 각 폴더에 있습니다.
