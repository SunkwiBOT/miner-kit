import { APP_TITLE } from "../../platform/platform.constants";

// ! Typed by hand on a phone: no letter or digit taken for another one.
const TOPIC_CHARS = "abcdefghjkmnpqrstuvwxyz23456789";
const RANDOM_CHARS = 16;

const TOPIC = /^[A-Za-z0-9_-]+$/;

const TOPIC_PREFIX = APP_TITLE.toLowerCase().replaceAll(" ", "-");

// ! A name nobody can guess: on a public server, it is all that keeps the notifications private.
export const randomTopic = (): string => {
  const random = Array.from(
    crypto.getRandomValues(new Uint8Array(RANDOM_CHARS)),
    (byte) => TOPIC_CHARS[byte % TOPIC_CHARS.length],
  );

  return `${TOPIC_PREFIX}-${random.join("")}`;
};

// ! Empty is the official server. ntfy answers at the root of its address only.
export const isServer = (server: string): boolean => {
  if (!server.trim()) {
    return true;
  }

  try {
    const { protocol, pathname, href } = new URL(server.trim());

    return ["http:", "https:"].includes(protocol) && pathname === "/" && !href.includes("?");
  } catch {
    return false;
  }
};

export const isTopic = (topic: string, max: number): boolean =>
  topic.length <= max && TOPIC.test(topic);
