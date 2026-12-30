# tweakterm (native)

[tweakterm](https://github.com/SungWoon/tweakterm)을 Electron 없이 Rust로 옮기는 중입니다.

```
cargo build --release
target\release\tweakterm.exe
target\release\tweakterm.exe --profile claude
```

옵션 `--profile`(`-p`), `--cwd`, `--default-cwd`, `--config`는 Electron 앱과 같습니다.

## 설정

Electron 앱과 같은 `%USERPROFILE%\.tweakterm\config.json`을 읽고, 저장하면 바로 반영합니다. 파일이 없으면 기본값으로 만듭니다.

되살릴 탭은 같은 폴더의 `session-native.json`에 따로 저장합니다. 여러 개를 띄우면 먼저 연 앱만 탭을 저장하고 되살립니다.

단축키는 `keys`를 따릅니다. 그 밖에 `Shift+PageUp`, `Shift+PageDown`으로 지나간 출력을 봅니다.

## 아직 없는 것

- 설정 화면(`Ctrl+,`는 설정 파일을 엶), 찾기, 링크
- `backgroundImage`, `backgroundImageOpacity`, `notifications`, 프로필의 `icon`
- PC에 설치된 글꼴. `fontFamily`에서 `Monoplex KR`과 `D2Coding`만 쓸 수 있음
- 컬러 이모지, 프로그램에 마우스 클릭 전달(휠만 전달)
- `Win+R`과 시작 메뉴 등록, 앱 아이콘

## 코드 구조

- `config.rs` 설정 읽기와 검사, `options.rs` 실행 옵션
- `view.rs` 창과 입력, `draw.rs` 그리기, `strip.rs` 제목 표시줄 배치
- `tab.rs` 탭 하나, `session.rs` ConPTY 프로세스, `crop.rs` 줄 숨김
- `tabs.rs` 탭 순서와 저장, `title.rs` 제목과 프롬프트 해석

글꼴 라이선스(SIL OFL 1.1)는 `assets/fonts`의 각 폴더에 있습니다.
