import type { Metadata } from "next";
import Analyzer from "@/components/Analyzer";
import SiteHeader from "@/components/SiteHeader";

export const metadata: Metadata = {
  title: "Программа",
  description: "Загрузите три снимка пробы воды и получите найденные объекты, сводку и описание.",
};

export default function AppPage() {
  return (
    <div className="app-page">
      <SiteHeader />
      <Analyzer />
    </div>
  );
}
