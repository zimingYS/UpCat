import type { App, Directive } from "vue";
import throttle from "./modules/throttle";

const directivesList: Record<string, Directive> = {
  throttle
};

const directives = {
  install: function (app: App<Element>) {
    Object.entries(directivesList).forEach(([key, directive]) => {
      app.directive(key, directive);
    });
  }
};

export default directives;
