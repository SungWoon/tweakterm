import { BEHAVIOR_SCHEMA } from '../../config/schema.js';
import { h } from './dom.js';
import { createControl } from './fields.js';
import { globalEntry } from './model.js';

const FIELDS = {
  restoreTabs: ['이전 탭 다시 열기', '시작할 때 지난번 탭의 순서, 이름, 프로필, 폴더를 되살립니다. 실행 중이던 프로그램은 새로 시작합니다.'],
  desktopNotifications: ['Windows 알림 띄우기', '보고 있지 않은 탭에서 claude가 답변을 끝내거나 확인을 기다릴 때 알립니다. 끄면 탭의 점만 표시됩니다.'],
};

export class BehaviorSection {
  label = '동작';

  #context;

  constructor(context) {
    this.#context = context;
  }

  structure() {
    return null;
  }

  build() {
    const rows = Object.entries(FIELDS).map(([key, [label, help]]) => {
      const control = createControl(BEHAVIOR_SCHEMA[key], (value) => this.#context.save(['behavior', key], value));
      const element = h('div', { className: 'field' },
        h('label', { className: 'row' }, h('span', { textContent: label }), control.element),
        h('small', { textContent: help }));
      return { element, sync: (next) => control.set(globalEntry(next, 'behavior', key).value) };
    });
    return {
      element: h('div', {}, ...rows.map((row) => row.element)),
      sync: (next) => rows.forEach((row) => row.sync(next)),
    };
  }
}
