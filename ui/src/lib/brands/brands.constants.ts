import { APP_TITLE, NAMED_TOOLS, OWN_CHANNELS, REPO_URL } from "../../platform/platform.constants";
import { channelUrl } from "../../platform/links";
import { IconName } from "../icons.constants";
import {
  APP_LOGO_URL,
  DISCORD_NAME,
  DISCORD_URL,
  GITHUB_NAME,
  PREMIUM_BOTS,
  SUPPORT_SERVER_NAME,
  TOPGG_URL,
} from "../partners.constants";

// ! How a brand's logo is drawn: a product's own logo, the app's pixel mark, a channel's square
// picture, a service's official icon in its official colour.
export enum BrandLook {
  PRODUCT = "PRODUCT",
  MINER = "MINER",
  CHANNEL = "CHANNEL",
  SERVICE = "SERVICE",
}

export type BrandLogoType =
  | { look: BrandLook.PRODUCT | BrandLook.MINER | BrandLook.CHANNEL; src: string }
  | { look: BrandLook.SERVICE; icon: IconName; tone: string };

export type BrandType = { name: string; url: string; logo: BrandLogoType };

// ! A brand as a control's label draws it: its logo and its name, never a link.
export type ControlBrandType = Omit<BrandType, "url">;

// ! One of the app's own streaming channels (`platform.constants`), drawn as a brand.
export type OwnChannelType = { name: string; login: string; picture: string };

// ! A tool a text of the app names (a companion extension, the store or manager it installs
// from, `platform.constants`): drawn like our brands, its logo a picture, `pixelated` for a pixel
// mark drawn at whole screen pixels like the app's own.
export type NamedToolType = { name: string; url: string; logo: string; pixelated: boolean };

// ! top.gg's official icon, in a sentence and as the lead icon of a button opening a vote page.
export const TOPGG_LOGO = {
  look: BrandLook.SERVICE,
  icon: IconName.TOPGG,
  tone: "text-brand-topgg",
} as const satisfies BrandLogoType;

// ! The one registry of the brands a text may name: the product sites, this app (its repository),
// our channels, top.gg, the support server and the tools the app's texts name. `BrandLink` draws
// them; `brandTerms` finds them.
export const BRANDS: readonly BrandType[] = [
  ...PREMIUM_BOTS.map(({ product, url, mark }) => ({
    name: product,
    url,
    logo: { look: BrandLook.PRODUCT as const, src: mark },
  })),
  { name: APP_TITLE, url: REPO_URL, logo: { look: BrandLook.MINER, src: APP_LOGO_URL } },
  ...OWN_CHANNELS.map((channel) => ({
    name: channel.name,
    url: channelUrl(channel.login),
    logo: { look: BrandLook.CHANNEL as const, src: channel.picture },
  })),
  { name: new URL(TOPGG_URL).host, url: TOPGG_URL, logo: TOPGG_LOGO },
  {
    name: SUPPORT_SERVER_NAME,
    url: DISCORD_URL,
    logo: { look: BrandLook.SERVICE, icon: IconName.DISCORD, tone: "text-brand-discord" },
  },
  ...NAMED_TOOLS.map((tool): BrandType => ({
    name: tool.name,
    url: tool.url,
    logo: { look: tool.pixelated ? BrandLook.MINER : BrandLook.PRODUCT, src: tool.logo },
  })),
];

// ! The services a control's label may name (« Link a Steam account »): drawn there with their logo
// left of the name like our brands, never as a link; a sentence keeps them plain words.
export const CONTROL_SERVICES: readonly ControlBrandType[] = [
  {
    name: DISCORD_NAME,
    logo: { look: BrandLook.SERVICE, icon: IconName.DISCORD, tone: "text-brand-discord" },
  },
  {
    name: "Telegram",
    logo: { look: BrandLook.SERVICE, icon: IconName.TELEGRAM, tone: "text-brand-telegram" },
  },
  { name: "Steam", logo: { look: BrandLook.SERVICE, icon: IconName.STEAM, tone: "" } },
  { name: GITHUB_NAME, logo: { look: BrandLook.SERVICE, icon: IconName.GITHUB, tone: "" } },
];

// ! One of our own channels by its login, `undefined` for any other channel.
export const ownChannel = (login: string): OwnChannelType | undefined =>
  OWN_CHANNELS.find((channel) => channel.login === login);

// ! The product sites' hosts, an address of which is drawn as a link (bold, no logo).
export const SITE_HOSTS: readonly string[] = PREMIUM_BOTS.map((bot) => new URL(bot.url).host);

// ! Where « the extension » of a sentence links, on the site the app talks to.
export const EXTENSION_PATH = "/extension";
