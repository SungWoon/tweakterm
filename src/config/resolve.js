import { isObject, pickAppearance, pickBehavior, pickColors, pickKeys, pickLaunch, pickWindow } from './validate.js';

const own = (object, key) => (isObject(object) && Object.hasOwn(object, key) ? object[key] : undefined);

export const expandEnv = (value, env) =>
  value.replace(/%([^%]+)%/g, (whole, name) => env[name] ?? whole);

const profilesOf = (defaults, user) => (isObject(user.profiles) ? user.profiles : defaults.profiles);

export const profileNames = (defaults, user) => Object.keys(profilesOf(defaults, user));

export function resolveSettings(defaults, user, requestedProfile, env = process.env) {
  const errors = [];
  const profiles = profilesOf(defaults, user);
  const name = requestedProfile || user.defaultProfile || defaults.defaultProfile;
  let profile = own(profiles, name);
  if (!isObject(profile)) {
    errors.push(`profile "${name}" does not exist`);
    profile = defaults.profiles[defaults.defaultProfile];
  }

  const path = `profiles.${name}`;
  const launch = pickLaunch(profile, path, errors);
  if (!launch.command) {
    errors.push(`${path}.command is missing`);
    launch.command = defaults.profiles[defaults.defaultProfile].command;
  }

  const appearance = {
    ...defaults.appearance,
    ...pickAppearance(user.appearance, 'appearance', errors),
    ...pickAppearance(profile.appearance, `${path}.appearance`, errors),
  };
  appearance.backgroundImage = expandEnv(appearance.backgroundImage, env);

  const fallbackColors = defaults.colorSchemes[defaults.appearance.colorScheme];
  const scheme = own(user.colorSchemes, appearance.colorScheme)
    ?? own(defaults.colorSchemes, appearance.colorScheme);
  if (!scheme) errors.push(`color scheme "${appearance.colorScheme}" does not exist`);

  return {
    profile: name,
    launch: {
      command: expandEnv(launch.command, env),
      args: launch.args ?? [],
      cwd: expandEnv(launch.cwd ?? '', env),
      icon: expandEnv(launch.icon ?? '', env),
      env: launch.env ?? {},
    },
    window: { ...defaults.window, ...pickWindow(user.window, 'window', errors) },
    behavior: { ...defaults.behavior, ...pickBehavior(user.behavior, 'behavior', errors) },
    appearance,
    colors: {
      ...fallbackColors,
      ...pickColors(scheme, `colorSchemes.${appearance.colorScheme}`, errors),
    },
    keys: { ...defaults.keys, ...pickKeys(user.keys, defaults.keys, errors) },
    errors,
  };
}
