// French (0058): one dictionary per screen, keyed by the English sentence.
import { common } from "./common";
import { wording } from "./wording";
import { listening } from "./listening";
import { cards } from "./cards";
import { connections } from "./connections";
import { engine } from "./engine";
import { setup } from "./setup";
import { home } from "./home";
import { albums } from "./albums";
import { patches } from "./patches";

export const fr: Record<string, string> = { ...common, ...wording, ...listening, ...cards, ...connections, ...engine, ...setup, ...home, ...albums, ...patches };
