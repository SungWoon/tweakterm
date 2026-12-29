import { APPEARANCE_SCHEMA, WINDOW_SCHEMA } from '../../config/schema.js';
import { familyList, FONT_CHOICES, primaryFamily } from '../fonts.js';
import { button, h, selectBox } from './dom.js';
import { createControl } from './fields.js';
import { appearanceEntry, globalEntry, overrides, profilesOf, schemeNames } from './model.js';

const SHARED = '';
const OTHER_FONT = '';

const WINDOW_LABELS = { cols: '가로(글자 수)', rows: '세로(줄 수, 숨긴 줄 제외)' };

const GROUPS = {
  '줄 숨김': {
    hideTop: '위에서 숨길 줄 수',
    hideBottom: '아래에서 숨길 줄 수',
    revealCursor: '커서가 숨긴 줄에 있으면 보이기',
  },
  창: {
    titleBar: '제목 표시줄과 탭',
    padding: '안쪽 여백(px)',
    opacity: '창 투명도',
    backgroundImage: '배경 이미지',
    backgroundImageOpacity: '배경 이미지 진하기',
  },
  글자: {
    colorScheme: '색상표',
    fontFamily: '글꼴 (앞에서부터 우선)',
    fontSize: '글자 크기',
    lineHeight: '줄 간격',
    cursorStyle: '커서 모양',
    cursorBlink: '커서 깜빡임',
    scrollback: '스크롤로 되돌려 볼 줄 수',
  },
};

export class AppearanceSection {
  label = '모양';

  #context;
  #scope = null;

  constructor(context) {
    this.#context = context;
  }

  structure(config) {
    return [Object.keys(profilesOf(config)), schemeNames(config)];
  }

  build(config) {
    const profiles = Object.keys(profilesOf(config));
    if (!profiles.includes(this.#scope)) this.#scope = null;
    const scope = selectBox(
      [[SHARED, '모든 프로필'], ...profiles.map((name) => [name, `${name} 프로필만`])],
      this.#scope ?? SHARED,
      (value) => {
        this.#scope = value === SHARED ? null : value;
        this.#context.rebuild();
      },
    );
    const rows = [];
    const groups = Object.entries(GROUPS).map(([title, fields]) => {
      const built = Object.entries(fields).map(([key, label]) => this.#row(config, key, label));
      if (fields.fontFamily) built.splice(Object.keys(fields).indexOf('fontFamily'), 0, this.#fontRow());
      rows.push(...built);
      return h('fieldset', {}, h('legend', { textContent: title }), ...built.map((row) => row.element));
    });
    const sizeRows = Object.entries(WINDOW_LABELS).map(([key, label]) => this.#sizeRow(key, label));
    rows.push(...sizeRows);
    const windowSize = h('fieldset', {},
      h('legend', { textContent: '창 크기 (모든 프로필)' }),
      ...sizeRows.map((row) => row.element),
      button('지금 창 크기로 저장', () => this.#context.save(['window'], this.#context.currentGrid())));
    return {
      element: h('div', {},
        h('label', { className: 'row' }, h('span', { textContent: '적용 대상' }), scope), ...groups, windowSize),
      sync: (next) => rows.forEach((row) => row.sync(next)),
    };
  }

  #fontRow() {
    const scope = this.#scope;
    const picker = selectBox([...FONT_CHOICES, [OTHER_FONT, '직접 입력']], OTHER_FONT, (family) => {
      if (family === OTHER_FONT) return;
      const { path } = appearanceEntry(this.#context.config(), scope, 'fontFamily');
      this.#context.save(path, familyList(family));
    });
    return {
      element: h('label', { className: 'row' }, h('span', { textContent: '글꼴 고르기' }), picker),
      sync: (next) => {
        const family = primaryFamily(appearanceEntry(next, scope, 'fontFamily').value);
        picker.value = FONT_CHOICES.some(([name]) => name === family) ? family : OTHER_FONT;
      },
    };
  }

  #sizeRow(key, label) {
    const save = (value) => this.#context.save(['window', key], value);
    const control = createControl(WINDOW_SCHEMA[key], save);
    const reset = button('↺', () => save(undefined), { className: 'reset', title: '기본값으로 되돌리기' });
    return {
      element: h('div', { className: 'field' },
        h('label', { className: 'row' }, h('span', { textContent: label }), control.element), reset),
      sync: (next) => {
        const { value, canReset } = globalEntry(next, 'window', key);
        control.set(value);
        reset.style.visibility = canReset ? 'visible' : 'hidden';
      },
    };
  }

  #row(config, key, label) {
    const scope = this.#scope;
    const { path } = appearanceEntry(config, scope, key);
    const schema = key === 'colorScheme' ? { options: schemeNames(config) } : APPEARANCE_SCHEMA[key];
    const control = createControl(schema, (value) => this.#context.save(path, value));
    const reset = button('↺', () => this.#context.save(path, undefined), {
      className: 'reset',
      title: scope === null ? '기본값으로 되돌리기' : '모든 프로필 값을 따르기',
    });
    const note = h('small');
    const browse = key === 'backgroundImage'
      ? button('찾기', async () => {
        const file = await this.#context.pickFile('image');
        if (file) this.#context.save(path, file);
      })
      : null;
    return {
      element: h('div', { className: 'field' },
        h('label', { className: 'row' }, h('span', { textContent: label }), control.element), browse, reset, note),
      sync: (next) => {
        const { value, canReset } = appearanceEntry(next, scope, key);
        if (!control.element.contains(document.activeElement)) control.set(value);
        reset.style.visibility = canReset ? 'visible' : 'hidden';
        const active = this.#context.activeProfile();
        note.textContent = scope === null && overrides(next, active, key)
          ? `현재 탭은 ${active} 프로필에 따로 정한 값을 씁니다`
          : '';
      },
    };
  }
}
