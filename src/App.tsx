import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from "react";
import ProcessCard from "./ProcessCard";
import "./App.css";

interface ProcessInfo {
  id: string,
  name: string,
  running_time_formatted: string,
  memory_in_bytes: number
}

const App: React.FC = () => {
  const [processes, setProcesses] = useState<ProcessInfo[]>();
  const [maxMemoryProcess, setMaxMemoryInfo] = useState<ProcessInfo | null>(null);
  const [maxRunningProcess, setMaxRunningInfo] = useState<ProcessInfo | null>(null);

  useEffect(() => {
    console.log(invoke);
    async function fetchData() {
      try {
        const processList = await invoke<ProcessInfo[]>("list_process");
        const maxMemoryProcess = await invoke<ProcessInfo>("max_memory_process");
        const maxRunningProcess = await invoke<ProcessInfo>("max_running_process");

        console.log(processList);

        setProcesses(processList);
        setMaxMemoryInfo(maxMemoryProcess);
        setMaxRunningInfo(maxRunningProcess);
      } catch (err) {
        const errorMsg = err instanceof Error ? err.message : String(err);
        console.error(errorMsg);
      }
      
    }
    fetchData();
    const interval = setInterval(fetchData, 1000);
    return () => clearInterval(interval);
    // return () => { };
  }, [])

  return (
    <main className="container">
      {maxMemoryProcess ? <ProcessCard title="Max Memory Process" process={maxMemoryProcess} /> : <h1>Max Memory Process is not available!</h1>}
      {maxRunningProcess && <ProcessCard title="Max Running Process" process={maxRunningProcess} />}

      <div className="process-list">
        {processes?.length ? processes.map(process => (
          <div key={process.id} className="process-item">
            <span>{process.name} (ID: {process.id})</span>
            <span>Running Time: {process.running_time_formatted}</span>
            <span>Memory: {process.memory_in_bytes} bytes</span>
          </div>
        )) : <h2>Process count: { processes?.length}</h2>}
      </div>
    </main>
  )
}

export default App;