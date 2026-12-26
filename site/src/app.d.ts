declare module '*/languages.yaml' {
  export interface LanguageColors {
    ansi: string[];
    hex?: string[];
    chip: string;
  }

  export interface LanguageEntry {
    type: string;
    ascii: string;
    colors: LanguageColors;
    icon?: string;
  }

  const languages: Record<string, LanguageEntry>;
  export default languages;
}
