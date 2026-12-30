# tweakterm (native 시제품)

[tweakterm](https://github.com/SungWoon/tweakterm)을 Electron 없이 Rust로 옮길 수 있는지 확인하는 시제품입니다. 탭 하나만 엽니다.

```
cargo build --release
target\release\tweakterm.exe
target\release\tweakterm.exe --hide-bottom 2 claude.exe
```

| 옵션 | 내용 |
| --- | --- |
| `--hide-top`, `--hide-bottom` | 위/아래에서 숨길 줄 수 |
| `--font-size` | 글자 크기(기본 14) |
| `--cwd` | 시작 폴더 |
| 그 뒤의 값 | 실행할 명령(기본 `pwsh.exe -NoLogo`) |

| 키 | 동작 |
| --- | --- |
| `Ctrl+C` | 선택한 글자가 있으면 복사, 없으면 중단 |
| `Ctrl+Shift+C`, `Ctrl+V` | 복사, 붙여넣기 |
| `Ctrl+Shift+H` | 줄 숨김 켜기/끄기 |
| `Shift+PageUp`, `Shift+PageDown` | 지나간 출력 보기 |

아직 없는 것: 탭, 설정 파일과 설정 화면, 찾기, 링크, 배경 이미지와 투명도, 컬러 이모지, 프로그램에 마우스 클릭 전달(휠만 전달).

글꼴 Monoplex KR의 라이선스는 `assets/fonts/LICENSE.md`에 있습니다.
