import type { Preview } from '@storybook/react-vite'
import '../src/index.css'

const VIEWPORTS = {
  mobile: { name: 'Mobile', styles: { width: '375px', height: '812px' } },
  tablet: { name: 'Tablet', styles: { width: '768px', height: '1024px' } },
  desktop: { name: 'Desktop', styles: { width: '1280px', height: '800px' } },
  iosPhone: { name: 'iPhone 14', styles: { width: '390px', height: '844px' } },
  iosTablet: { name: 'iPad Air', styles: { width: '820px', height: '1180px' } },
  androidPhone: { name: 'Pixel 6', styles: { width: '360px', height: '800px' } },
  androidTablet: { name: 'Galaxy Tab', styles: { width: '800px', height: '1280px' } },
  desktopMac: { name: 'macOS Retina', styles: { width: '1280px', height: '800px' } },
};

const preview: Preview = {
  parameters: {
    viewport: {
      viewports: VIEWPORTS,
      defaultViewport: 'mobile',
    },
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/i,
      },
    },
    a11y: {
      test: 'error',
    },
  },
  globalTypes: {
    locale: {
      name: 'Locale',
      description: 'Internationalization locale',
      toolbar: {
        icon: 'globe',
        items: [
          { value: 'en', title: 'English', right: '🇺🇸' },
          { value: 'es', title: 'Español', right: '🇲🇽' },
        ],
        dynamicTitle: true,
      },
    },
    theme: {
      name: 'Theme',
      description: 'Color theme',
      toolbar: {
        icon: 'paintbrush',
        items: [
          { value: 'dark', title: 'Dark', icon: 'moon' },
          { value: 'light', title: 'Light', icon: 'sun' },
        ],
        dynamicTitle: true,
      },
    },
  },
  initialGlobals: {
    locale: 'en',
    theme: 'dark',
  },
};

export default preview;