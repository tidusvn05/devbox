// @ts-check
import withNuxt from "./.nuxt/eslint.config.mjs";

export default withNuxt({
  rules: {
    // Forbid v-html to prevent XSS with user-controlled data
    "vue/no-v-html": "error",

    // Enforce consistent component naming
    "vue/component-name-in-template-casing": ["error", "PascalCase"],

    // No unused vars
    "@typescript-eslint/no-unused-vars": [
      "warn",
      { argsIgnorePattern: "^_", varsIgnorePattern: "^_" },
    ],

    // No explicit any in production code
    "@typescript-eslint/no-explicit-any": "warn",

    // Consistent type imports
    "@typescript-eslint/consistent-type-imports": [
      "error",
      { prefer: "type-imports" },
    ],
  },
});
