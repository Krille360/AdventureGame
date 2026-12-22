import globals from 'globals'
export default [{ files: ['src/**/*.js', 'scripts/**/*.mjs'], languageOptions: { ecmaVersion: 2024, sourceType: 'module', globals: { ...globals.browser, ...globals.node } }, rules: { 'no-undef': 'error', 'no-unused-vars': ['warn', { args: 'none', caughtErrors: 'none' }], 'no-dupe-keys': 'error', 'no-const-assign': 'error', 'no-unreachable': 'error' } }]
