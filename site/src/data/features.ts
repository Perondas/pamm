export interface Feature {
  title: string;
  body: string;
}

export const features: Feature[] = [
  {
    title: "Many packs, one repository",
    body: "Host every mod pack your community uses in one place. Packs can inherit from multiple parents, so a base pack with core mods can be extended by event-specific packs.",
  },
  {
    title: "Delta patching",
    body: "Only the parts of a PBO that changed between versions are downloaded. Saves bandwidth for both server and players.",
  },
  {
    title: "Hidden packs",
    body: "Keep work-in-progress or purely technical packs out of normal player lists. Hidden packs are available in mission maker mode.",
  },
  {
    title: "Speedy",
    body: "pamm is written to be fast, whether downloading changes or building the repository server side.",
  },
  {
    title: "Cheap packs",
    body: "A pack is just a couple of files. Easy to create and delete, which makes one-off event packs easy.",
  },
  {
    title: "Optional addons",
    body: "Packs can ship optional addons that players toggle on or off.",
  },
  {
    title: "Repository-wide launch parameters",
    body: "Set launch parameters once for every pack in a repository.",
  },
  {
    title: "Steam workshop addons",
    body: "Packs can include addons straight from the Steam workshop instead of hosting them. Players are pointed at anything they still need to subscribe to when syncing.",
  },
  {
    title: "CDLC support",
    body: "Packs can enable multiple CDLCs. Players who do not own them automatically get the compatible mods loaded instead.",
  },
  {
    title: "External addons",
    body: "Players can load local addons, with their workshop subscriptions being detected automatically.",
  },
  {
    title: "Local packs",
    body: "Packs that only exist on your machine are useful for testing, mission making or private mod lists.",
  },
  {
    title: "Server deployment",
    body: "Deploy a pack to a dedicated server. pamm links or copies addons, copies keys, writes launch parameters and starts the server.",
  },
  {
    title: "Mission maker mode",
    body: "Extra GUI tools let mission makers control user settings, manage local packs, show hidden packs and open the repository on disk.",
  },
  {
    title: "Full Linux support",
    body: "Runs natively on Linux, with both native and Flatpak Steam supported.",
  },
  {
    title: "GUI and CLI",
    body: "All player features are available in both interfaces. Server administration tools are available through the CLI.",
  },
  {
    title: "Customizable GUI",
    body: "Change the GUI color to fit your unit and add your own icons and banner images.",
  },
];
