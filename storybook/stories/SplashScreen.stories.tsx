import type { Meta, StoryObj } from '@storybook/react-vite';

const SplashScreen = () => (
  <div className="flex items-center justify-center min-h-screen bg-gray-950 text-white">
    <div className="text-center space-y-4">
      <p className="text-6xl">♈</p>
      <h1 className="text-3xl font-bold tracking-tight">Zodiac</h1>
      <p className="text-sm text-gray-400">Loading...</p>
    </div>
  </div>
);

const meta: Meta = {
  title: 'Pages/SplashScreen',
  component: SplashScreen,
  parameters: {
    layout: 'fullscreen',
  },
};

export default meta;
type Story = StoryObj;

export const Default: Story = {};
