import type { Meta, StoryObj } from '@storybook/react-vite';

const i18n: Record<string, Record<string, string>> = {
  en: { loading: 'Loading...' },
  es: { loading: 'Cargando...' },
};

const themeStyles = {
  dark: 'bg-gray-950 text-white',
  light: 'bg-white text-gray-900',
} as const;

const loadingTextColor = {
  dark: 'text-gray-400',
  light: 'text-gray-500',
} as const;

interface SplashScreenProps {
  theme?: 'dark' | 'light';
  locale?: string;
}

const SplashScreen = ({ theme = 'dark', locale = 'en' }: SplashScreenProps) => {
  const t = i18n[locale] ?? i18n.en;
  const bg = themeStyles[theme];
  const loadingColor = loadingTextColor[theme];

  return (
    <div className={`flex items-center justify-center min-h-screen ${bg}`}>
      <div className="text-center space-y-4">
        <p className="text-6xl" aria-hidden="true">♈</p>
        <h1 className="text-3xl font-bold tracking-tight">Zodiac</h1>
        <p className={`text-sm ${loadingColor}`} role="status" aria-live="polite">
          {t.loading}
        </p>
      </div>
    </div>
  );
};

const meta: Meta<SplashScreenProps> = {
  title: 'Pages/SplashScreen',
  component: SplashScreen,
  parameters: {
    layout: 'fullscreen',
  },
  render: (_args, { globals }) => (
    <SplashScreen
      theme={globals.theme ?? 'dark'}
      locale={globals.locale ?? 'en'}
    />
  ),
};

export default meta;
type Story = StoryObj<SplashScreenProps>;

export const Default: Story = {};

export const Dark: Story = {
  globals: { theme: 'dark' },
};

export const Light: Story = {
  globals: { theme: 'light' },
};

export const EnglishDark: Story = {
  globals: { locale: 'en', theme: 'dark' },
};

export const EnglishLight: Story = {
  globals: { locale: 'en', theme: 'light' },
};

export const SpanishDark: Story = {
  globals: { locale: 'es', theme: 'dark' },
};

export const SpanishLight: Story = {
  globals: { locale: 'es', theme: 'light' },
};
