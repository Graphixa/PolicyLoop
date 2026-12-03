export type View = 'home' | 'library' | 'published' | 'reviews' | 'settings';

export const viewLabel: Record<View, string> = {
  home: 'Home',
  library: 'Library',
  published: 'Published',
  reviews: 'Review dates',
  settings: 'Settings',
};
