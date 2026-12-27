import js from '@eslint/js';
import tseslint from 'typescript-eslint';

export default tseslint.config(
  { ignores: ['dist', 'src-tauri/target'] },
  {
    files: ['src/**/*.{ts,tsx}', 'vite.config.ts'],
    extends: [js.configs.recommended],
    languageOptions: { parser: tseslint.parser },
    rules: {
      'no-undef': 'off', // TypeScript checks names and browser/Node globals.
      'no-unused-vars': 'off', // TypeScript's noUnusedLocals/noUnusedParameters cover this.
      eqeqeq: ['error', 'always'],
    },
  },
);
