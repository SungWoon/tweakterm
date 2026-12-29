const own = (object, key) => (object && Object.hasOwn(object, key) ? object[key] : undefined);

export const profilesOf = ({ defaults, user }) => user.profiles ?? defaults.profiles;

export const defaultProfileOf = ({ defaults, user }) => user.defaultProfile ?? defaults.defaultProfile;

export const schemeNames = ({ defaults, user }) =>
  [...new Set([...Object.keys(defaults.colorSchemes), ...Object.keys(user.colorSchemes ?? {})])];

export const isBuiltInScheme = ({ defaults }, name) => Object.hasOwn(defaults.colorSchemes, name);

export function schemeColors({ defaults, user }, name) {
  const fallback = defaults.colorSchemes[defaults.appearance.colorScheme];
  return { ...fallback, ...(own(user.colorSchemes, name) ?? own(defaults.colorSchemes, name)) };
}

// profile === null means the settings shared by every profile.
export function appearanceEntry(config, profile, key) {
  const { defaults, user } = config;
  const base = defaults.appearance[key];
  const shared = own(user.appearance, key);
  if (profile === null) {
    return {
      path: ['appearance', key],
      value: shared ?? base,
      canReset: shared !== undefined && shared !== base,
    };
  }
  const override = own(own(profilesOf(config), profile)?.appearance, key);
  return {
    path: ['profiles', profile, 'appearance', key],
    value: override ?? shared ?? base,
    canReset: override !== undefined,
  };
}

// Settings outside the profiles: section is "window" or "behavior".
export const globalEntry = ({ defaults, user }, section, key) => {
  const value = own(user[section], key) ?? defaults[section][key];
  return { value, canReset: value !== defaults[section][key] };
};

export const overrides = (config, profile, key) =>
  own(own(profilesOf(config), profile)?.appearance, key) !== undefined;

export function duplicateShortcuts(keys) {
  const used = Object.values(keys).filter(Boolean);
  return new Set(used.filter((shortcut, index) => used.indexOf(shortcut) !== index));
}
