import assert from 'node:assert/strict';
import test from 'node:test';
import { plainTitle } from '../src/renderer/plain-title.js';

test('emoji and busy marks are left out of the title', () => {
  const titles = {
    '✳ Claude Code': 'Claude Code',
    '◐ Fix bug': 'Fix bug',
    '⠋ npm install': 'npm install',
    '🚀 빌드 👨‍👩‍👧 서버 🇰🇷': '빌드 서버',
    'a 👍🏽 b ❤️': 'a b',
    '1️⃣ first': 'first',
    '🔥': '',
  };
  for (const [title, plain] of Object.entries(titles)) assert.equal(plainTitle(title), plain);
});

test('ordinary text stays as it is', () => {
  for (const title of ['서버 #1 * 2', 'C++ → build ©', 'pwsh']) assert.equal(plainTitle(title), title);
});
