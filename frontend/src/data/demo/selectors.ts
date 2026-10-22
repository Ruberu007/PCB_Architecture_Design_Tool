import { demoSources } from './workspace';
export const findDemoSource = (id: string | null) => demoSources.find((source) => source.id === id);
