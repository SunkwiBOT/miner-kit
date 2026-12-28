// ! As the server counts it: characters, not UTF-16 units, without the blanks around them.
export const passwordLength = (password: string): number => Array.from(password.trim()).length;
