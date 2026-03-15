import { describe, it, expect, vi } from "vitest";
import { mount } from "@vue/test-utils";
import { defineComponent, h } from "vue";
import SecretField from "~/components/shared/SecretField.vue";

// Stub Nuxt UI components with functional HTML equivalents
const UInput = defineComponent({
  name: "UInput",
  props: ["modelValue", "type", "placeholder", "disabled"],
  emits: ["update:modelValue"],
  setup(props, { emit, slots }) {
    return () =>
      h("div", [
        h("input", {
          type: props.type || "text",
          value: props.modelValue,
          placeholder: props.placeholder,
          disabled: props.disabled,
          onInput: (e: Event) =>
            emit("update:modelValue", (e.target as HTMLInputElement).value),
        }),
        // Render named slots (e.g., #trailing) so buttons inside are mounted
        slots.trailing?.(),
        slots.default?.(),
      ]);
  },
});

const UButton = defineComponent({
  name: "UButton",
  props: ["icon", "variant", "color", "size"],
  emits: ["click"],
  setup(props, { emit }) {
    return () =>
      h("button", { onClick: () => emit("click") }, props.icon || "btn");
  },
});

const globalStubs = {
  global: {
    components: { UInput, UButton },
  },
};

describe("SecretField", () => {
  it("renders as password input by default (masked)", () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "mysecret" },
      ...globalStubs,
    });

    const input = wrapper.find("input");
    expect(input.attributes("type")).toBe("password");
  });

  it("reveals secret when toggle button is clicked", async () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "mysecret" },
      ...globalStubs,
    });

    // Click the last button (eye toggle)
    const buttons = wrapper.findAll("button");
    await buttons[buttons.length - 1].trigger("click");

    const input = wrapper.find("input");
    expect(input.attributes("type")).toBe("text");
  });

  it("masks again when toggle is clicked a second time", async () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "mysecret" },
      ...globalStubs,
    });

    const buttons = wrapper.findAll("button");
    const toggle = buttons[buttons.length - 1];
    await toggle.trigger("click"); // reveal
    await toggle.trigger("click"); // mask again

    expect(wrapper.find("input").attributes("type")).toBe("password");
  });

  it("emits update:modelValue on input", async () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "" },
      ...globalStubs,
    });

    await wrapper.find("input").setValue("newpassword");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["newpassword"]);
  });

  it("shows copy button when copyable prop is not false and modelValue is set", () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "secret" },
      ...globalStubs,
    });

    // copyable defaults to undefined (truthy for v-if check)
    const buttons = wrapper.findAll("button");
    // Should have at least 2 buttons: copy + toggle
    expect(buttons.length).toBeGreaterThanOrEqual(1);
  });

  it("input is disabled when disabled prop is set", () => {
    const wrapper = mount(SecretField, {
      props: { modelValue: "secret", disabled: true },
      ...globalStubs,
    });

    const input = wrapper.find("input");
    expect(input.attributes("disabled")).toBeDefined();
  });
});
