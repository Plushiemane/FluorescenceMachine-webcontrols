import './App.css'
import {useEffect, useState} from 'react'

const API_URL = 'http://x.x.x.x:x'; // Replace with your Pi's IP

interface DeviceState {
  motor: boolean;
  uva: boolean;
  uvb: boolean;
  uvc: boolean;
}

function App() {
  const [devices, setDevices] = useState<DeviceState>({
    motor: false,
    uva: false,
    uvb: false,
    uvc: false
  });
  const [cameraImage, setCameraImage] = useState<string>('');
  const [error, setError] = useState<string>('');

  const fetchStatus = async () => {
    try {
      const response = await fetch(`${API_URL}/api/status`);
      const data = await response.json();
      setDevices(data);
    } catch (err) {
      console.error('Failed to fetch status:', err);
      setError('Failed to connect to backend');
    }
  };

  const fetchCameraFrame = async () => {
    try {
      const response = await fetch(`${API_URL}/api/camera`);
      const data = await response.json();
      if (data.image) {
        setCameraImage(`data:image/jpeg;base64,${data.image}`);
      }
    } catch (err) {
      console.error('Failed to fetch camera:', err);
    }
  };

  const toggleDevice = async (device: string) => {
    const currentState = devices[device as keyof DeviceState];
    try {
      const response = await fetch(`${API_URL}/api/toggle`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ device, state: !currentState })
      });
      const data = await response.json();
      setDevices(data);
    } catch (err) {
      console.error('Failed to toggle device:', err);
    }
  };

  // Fetch initial status
  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    fetchStatus();
    // Poll camera feed every 500ms
    const interval = setInterval(fetchCameraFrame, 500);
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="container">
      <h1>Fluorescence Acquisition System</h1>
      
      {error && <p style={{color: '#ff6b6b'}}>{error}</p>}
      
      <div className="camera-container">
        <div className="camera-placeholder">
          {cameraImage ? (
            <img src={cameraImage} alt="Camera feed" style={{width: '100%', height: '100%', objectFit: 'contain'}} />
          ) : (
            <p>Loading camera...</p>
          )}
        </div>
      </div>

      <div className="controls">
        <button 
          className={`control-btn ${devices.motor ? 'active' : ''}`}
          onClick={() => toggleDevice('motor')}
        >
          {devices.motor ? '⏸ Stop Motor' : '▶ Run Motor'}
        </button>
        
        <button 
          className={`control-btn led-btn ${devices.uva ? 'active' : ''}`}
          onClick={() => toggleDevice('uva')}
        >
          💡 LED UVA
        </button>
        
        <button 
          className={`control-btn led-btn ${devices.uvb ? 'active' : ''}`}
          onClick={() => toggleDevice('uvb')}
        >
          💡 LED UVB
        </button>
        
        <button 
          className={`control-btn led-btn ${devices.uvc ? 'active' : ''}`}
          onClick={() => toggleDevice('uvc')}
        >
          💡 LED UVC
        </button>
      </div>
    </div>
  )
}

export default App
