# tweakterm (native)

[tweakterm](https://github.com/SungWoon/tweakterm)을 Electron 없이 Rust로 옮긴 Windows 터미널입니다. 화면 위아래의 줄을 원하는 만큼 숨길 수 있습니다.

## 빌드와 실행

Rust(MSVC)와 Visual Studio C++ 빌드 도구가 필요합니다.

```
cargo build --release
target\release\tweakterm.exe
target\release\tweakterm.exe --profile claude
```

옵션 `--profile`(`-p`), `--cwd`, `--default-cwd`, `--config`는 Electron 앱과 같습니다.

## `Win+R`과 시작 메뉴에 등록

```
target\release\tweakterm.exe --register
target\release\tweakterm.exe --unregister
```

`--register`는 실행 파일을 `%LOCALAPPDATA%\Programs\tweakterm`에 복사하고, 시작 메뉴 바로가기와 `tw` 명령을 만듭니다. Electron 앱이 만든 등록이 있으면 이 앱을 열도록 바뀝니다. 새로 빌드한 뒤에는 다시 실행하세요.

## 설정

제목 표시줄의 톱니바퀴나 `Ctrl+,`로 설정 화면을 엽니다. 설정은 Electron 앱과 같은 `%USERPROFILE%\.tweakterm\config.json`에 저장하며, 파일을 직접 고쳐도 바로 반영합니다. 파일이 없으면 기본값으로 만듭니다.

되살릴 탭은 같은 폴더의 `session-native.json`에 따로 저장합니다. 여러 개를 띄우면 먼저 연 앱만 탭을 저장하고 되살립니다.

`fontFamily`에는 앱에 포함된 `Monoplex KR`, `D2Coding`과 PC에 설치된 글꼴을 쓸 수 있습니다.

## 쓰는 법

- 찾기: `Ctrl+Shift+F`. `Enter`는 위로, `Shift+Enter`는 아래로 이동
- 링크: `Ctrl`을 누르고 웹 주소나 파일 경로를 클릭. 파일은 VS Code로, 폴더는 탐색기로 엶
- 지나간 출력: 휠, `Shift+PageUp`, `Shift+PageDown`
- 마우스를 쓰는 프로그램 안에서 글자 선택: `Shift`를 누르고 끌기

## Electron 앱과 다른 점

- 설정 화면의 인수는 한 줄에 공백으로 구분해 적고, 공백이 든 인수는 `"`로 묶음
- 투명도 같은 값은 슬라이더 대신 숫자와 `-`, `+` 버튼으로 바꿈
- 글자를 이어 그리는 합자(ligature)와 여러 글자로 된 이모지 조합은 지원하지 않음

## 코드 구조

- `config.rs` 설정 읽기와 검사, `options.rs` 실행 옵션
- `view.rs` 창과 입력, `draw.rs` 그리기, `strip.rs` 제목 표시줄 배치
- `settings.rs` 설정 화면의 내용과 배치, `draw_settings.rs` 설정 화면 그리기
- `font.rs` 글꼴, `picture.rs` 배경 이미지와 아이콘, `win32.rs` 등록과 대화 상자
- `lines.rs` 여러 줄로 나뉜 출력 합치기와 찾기, `links.rs` 주소와 경로 찾기
- `tab.rs` 탭 하나, `session.rs` ConPTY 프로세스, `crop.rs` 줄 숨김
- `tabs.rs` 탭 순서와 저장, `title.rs` 제목과 프롬프트 해석

글꼴 라이선스(SIL OFL 1.1)는 `assets/fonts`의 각 폴더에 있습니다.
