import { button, h, nameAdder, selectBox } from './dom.js';
import { textBox } from './fields.js';
import { defaultProfileOf, profilesOf } from './model.js';

const NEW_PROFILE = { command: 'pwsh.exe' };

const splitLines = (text) => text.split('\n').map((line) => line.trim()).filter(Boolean);

export class ProfilesSection {
  label = '프로필';

  #context;

  constructor(context) {
    this.#context = context;
  }

  structure(config) {
    return [Object.keys(profilesOf(config)), defaultProfileOf(config)];
  }

  build(config) {
    const names = Object.keys(profilesOf(config));
    const defaultProfile = defaultProfileOf(config);
    const picker = selectBox(names.map((name) => [name, name]), defaultProfile, (name) =>
      this.#context.save(['defaultProfile'], name));
    const cards = names.map((name) => this.#card(name, name === defaultProfile));
    return {
      element: h('div', {},
        h('label', { className: 'row' }, h('span', { textContent: '시작할 때 열 프로필' }), picker),
        h('p', { textContent: '실행 파일, 인수, 시작 폴더는 새로 여는 탭부터 적용됩니다.' }),
        ...cards.map((card) => card.element),
        nameAdder('새 프로필 이름', '추가', names, (name) => this.#context.save(['profiles', name], NEW_PROFILE))),
      sync: (next) => cards.forEach((card) => card.sync(next)),
    };
  }

  #card(name, isDefault) {
    const save = (key, value) => this.#context.save(['profiles', name, key], value);
    const command = textBox(null, (value) => {
      if (value.trim()) save('command', value.trim());
      else this.#context.rebuild();
    });
    const cwd = textBox(null, (value) => save('cwd', value.trim() || undefined));
    cwd.element.placeholder = 'tw를 실행한 폴더';
    const icon = textBox(null, (value) => save('icon', value.trim() || undefined));
    icon.element.placeholder = '실행 파일의 아이콘';
    const browseIcon = button('찾기', async () => {
      const file = await this.#context.pickFile('icon');
      if (file) save('icon', file);
    });
    const args = h('textarea', { rows: 2, placeholder: '한 줄에 하나씩', spellcheck: false });
    args.onchange = () => {
      const lines = splitLines(args.value);
      save('args', lines.length ? lines : undefined);
    };
    const remove = button('삭제', () => this.#context.save(['profiles', name], undefined), {
      disabled: isDefault,
      title: isDefault ? '시작할 때 열 프로필은 삭제할 수 없습니다' : '',
    });
    const row = (label, element) => h('label', { className: 'row' }, h('span', { textContent: label }), element);
    return {
      element: h('fieldset', {},
        h('legend', { textContent: name }),
        row('실행 파일', command.element),
        row('인수', args),
        row('시작 폴더', cwd.element),
        h('div', { className: 'field' }, row('탭 아이콘', icon.element), browseIcon),
        remove),
      sync(next) {
        const profile = profilesOf(next)[name];
        const focused = document.activeElement;
        if (command.element !== focused) command.set(profile.command ?? '');
        if (cwd.element !== focused) cwd.set(profile.cwd ?? '');
        if (icon.element !== focused) icon.set(profile.icon ?? '');
        if (args !== focused) args.value = (profile.args ?? []).join('\n');
      },
    };
  }
}
