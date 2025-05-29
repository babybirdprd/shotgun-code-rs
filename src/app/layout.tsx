import type { Metadata } from "next";
import "@/styles/globals.css"; // Tailwind base styles

// If using Geist font from next/font (as in template)
// import { GeistSans } from "geist/font/sans";
// import { GeistMono } from "geist/font/mono";

export const metadata: Metadata = {
  title: "Shotgun Code",
  description: "One-click codebase blast for LLM workflows",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" suppressHydrationWarning> {/* suppressHydrationWarning for Tauri devtools potentially */}
      {/* <body className={`${GeistSans.variable} ${GeistMono.variable} antialiased`}> */}
      <body className="antialiased"> {/* Use default system fonts or configure Tailwind fonts */}
        {children}
        {/* Toaster component can be added here if using one globally */}
      </body>
    </html>
  );
}